use std::sync::{Arc, Mutex};

use chronos_core::PersonId;
use chronos_core::costs::{Attribution, CallMeta, Settled};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use uuid::Uuid;

use super::*;

/// Hält fest, was der Kanal der Hülle meldet: die Angaben und, ob der Anbieter berechnen kann.
#[derive(Clone, Default)]
struct Recording(Arc<Mutex<Vec<Booked>>>);

type Booked = (CallMeta, Option<Billing>);

impl CostSink for Recording {
    async fn metered<T: Send, E: Send>(
        &self,
        meta: CallMeta,
        call: impl Future<Output = Metered<T, E>> + Send,
    ) -> Settled<T, E> {
        let (result, billing) = match call.await {
            Metered::Succeeded { value, billing } => (Ok(value), Some(billing)),
            Metered::Failed { error, billing } => (Err(error), billing),
        };
        self.0.lock().unwrap().push((meta, billing));
        Settled {
            result,
            booking: Ok(None),
        }
    }
}

impl Recording {
    /// Anzahl der Aufrufe, die der Anbieter berechnen kann.
    fn billed(&self) -> usize {
        self.0
            .lock()
            .unwrap()
            .iter()
            .filter(|(_, billing)| billing.is_some())
            .count()
    }
}

/// Antworten des Mock-Servers auf `RCPT TO` und das Ende der Daten.
#[derive(Clone, Copy)]
struct Script {
    rcpt: &'static str,
    data_end: &'static str,
}

const ACCEPT: Script = Script {
    rcpt: "250 ok",
    data_end: "250 queued",
};

/// Ein einfacher SMTP-Server für eine Verbindung; liefert die empfangene Mail zurück.
async fn mock_server(script: Script) -> (u16, tokio::task::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let handle = tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        let (read, mut write) = stream.into_split();
        let mut read = BufReader::new(read);
        write.write_all(b"220 mock ready\r\n").await.unwrap();
        let mut received = String::new();
        let mut in_data = false;
        let mut line = String::new();
        loop {
            line.clear();
            if read.read_line(&mut line).await.unwrap() == 0 {
                break;
            }
            if in_data {
                if line == ".\r\n" {
                    in_data = false;
                    write
                        .write_all(format!("{}\r\n", script.data_end).as_bytes())
                        .await
                        .unwrap();
                } else {
                    received.push_str(&line);
                }
                continue;
            }
            let command = line.trim_end().to_ascii_uppercase();
            let reply = if command.starts_with("EHLO") || command.starts_with("HELO") {
                "250 mock".to_owned()
            } else if command.starts_with("MAIL") {
                "250 ok".to_owned()
            } else if command.starts_with("RCPT") {
                received.push_str(&format!("{}\r\n", line.trim_end()));
                script.rcpt.to_owned()
            } else if command == "DATA" {
                in_data = true;
                "354 go ahead".to_owned()
            } else if command == "QUIT" {
                write.write_all(b"221 bye\r\n").await.unwrap();
                break;
            } else {
                "250 ok".to_owned()
            };
            write
                .write_all(format!("{reply}\r\n").as_bytes())
                .await
                .unwrap();
        }
        received
    });
    (port, handle)
}

fn channel(port: u16, costs: Recording) -> EmailChannel<Recording> {
    let transport = AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous("127.0.0.1")
        .port(port)
        .build();
    EmailChannel::with_transport(transport, "Chronos <chronos@example.org>", costs).unwrap()
}

fn message() -> Message {
    Message {
        subject: "Neuer Termin: Übung".to_owned(),
        text: "Hallo,\nein neuer Termin wurde angelegt.".to_owned(),
        url: "https://chronos.example.org/termine/1".to_owned(),
    }
}

fn charge() -> Charge {
    Charge {
        person: PersonId::new(Uuid::from_u128(7)),
        team: Some(Uuid::from_u128(9)),
        trigger_name: "appointment.created".to_owned(),
        correlation_id: Uuid::from_u128(42),
    }
}

fn address() -> Target {
    Target::Address("anna@example.org".to_owned())
}

#[tokio::test]
async fn delivers_subject_text_and_recipient_to_the_relay() {
    let (port, server) = mock_server(ACCEPT).await;
    let costs = Recording::default();

    let outcome = channel(port, costs.clone())
        .send(&message(), &address(), &charge())
        .await;
    let received = server.await.unwrap();

    assert_eq!(outcome, Ok(Outcome::Delivered));
    assert!(
        received.contains("RCPT TO:<anna@example.org>"),
        "{received}"
    );
    assert!(
        received.contains("Subject: Neuer Termin: =?utf-8?b?w5xidW5n?="),
        "subject is encoded as UTF-8: {received}"
    );
    assert!(received.contains("ein neuer Termin wurde angelegt."));
    assert!(received.contains("Auto-Submitted: auto-generated"));
    assert!(received.contains("From: Chronos <chronos@example.org>"));
    assert!(received.contains("Content-Type: text/plain; charset=utf-8"));
    assert!(!received.contains("text/html"));
}

#[tokio::test]
async fn a_delivered_mail_is_reported_once_as_a_cost() {
    let (port, server) = mock_server(ACCEPT).await;
    let costs = Recording::default();

    channel(port, costs.clone())
        .send(&message(), &address(), &charge())
        .await
        .unwrap();
    server.await.unwrap();

    let recorded = costs.0.lock().unwrap().clone();
    assert_eq!(
        recorded,
        vec![(
            CallMeta {
                attribution: Attribution::Team(Uuid::from_u128(9)),
                trigger_name: "appointment.created".to_owned(),
                correlation_id: Uuid::from_u128(42),
                provider: "smtp".to_owned(),
                unit: "email".to_owned(),
            },
            Some(Billing {
                quantity: 1,
                amount: MicroEur::ZERO,
            })
        )]
    );
}

#[tokio::test]
async fn a_temporary_refusal_is_retryable_and_still_a_cost() {
    let (port, server) = mock_server(Script {
        rcpt: "451 try again later",
        data_end: "250 queued",
    })
    .await;
    let costs = Recording::default();

    let error = channel(port, costs.clone())
        .send(&message(), &address(), &charge())
        .await
        .unwrap_err();
    server.await.unwrap();

    assert!(error.retryable, "{error}");
    assert_eq!(costs.billed(), 1);
}

#[tokio::test]
async fn a_temporary_refusal_after_the_data_is_retryable_and_still_a_cost() {
    let (port, server) = mock_server(Script {
        rcpt: "250 ok",
        data_end: "452 mailbox full",
    })
    .await;
    let costs = Recording::default();

    let error = channel(port, costs.clone())
        .send(&message(), &address(), &charge())
        .await
        .unwrap_err();
    server.await.unwrap();

    assert!(error.retryable, "{error}");
    assert_eq!(costs.billed(), 1);
}

#[tokio::test]
async fn a_permanent_refusal_is_not_retryable_and_still_a_cost() {
    let (port, server) = mock_server(Script {
        rcpt: "550 no such user",
        data_end: "250 queued",
    })
    .await;
    let costs = Recording::default();

    let error = channel(port, costs.clone())
        .send(&message(), &address(), &charge())
        .await
        .unwrap_err();
    server.await.unwrap();

    assert!(!error.retryable, "{error}");
    assert_eq!(costs.billed(), 1);
}

#[tokio::test]
async fn an_unreachable_relay_is_retryable_and_no_cost() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);
    let costs = Recording::default();

    let error = channel(port, costs.clone())
        .send(&message(), &address(), &charge())
        .await
        .unwrap_err();

    assert!(error.retryable, "{error}");
    assert_eq!(costs.billed(), 0);
}

#[tokio::test]
async fn an_invalid_recipient_is_permanent_and_never_reaches_the_relay() {
    let (port, server) = mock_server(ACCEPT).await;
    let costs = Recording::default();

    let error = channel(port, costs.clone())
        .send(
            &message(),
            &Target::Address("kein-at-zeichen".to_owned()),
            &charge(),
        )
        .await
        .unwrap_err();
    server.abort();

    assert!(!error.retryable);
    assert!(!error.reason.contains("kein-at-zeichen"));
    assert_eq!(costs.billed(), 0);
}

#[tokio::test]
async fn a_push_target_is_a_permanent_error() {
    let costs = Recording::default();

    let error = channel(1, costs.clone())
        .send(
            &message(),
            &Target::Push(crate::PushTarget {
                endpoint: "https://push.example/x".to_owned(),
                p256dh: "k".to_owned(),
                auth: "a".to_owned(),
            }),
            &charge(),
        )
        .await
        .unwrap_err();

    assert!(!error.retryable);
    assert_eq!(costs.billed(), 0);
}

#[test]
fn an_invalid_sender_is_a_configuration_error() {
    let config = SmtpConfig {
        host: "smtp.example.org".to_owned(),
        port: 587,
        login: None,
        from: "kein absender".to_owned(),
        tls: SmtpTls::StartTls,
        ca_file: None,
    };

    assert!(EmailChannel::new(&config, Recording::default()).is_err());
}

#[test]
fn the_configuration_hides_the_password_in_debug_output() {
    let config = SmtpConfig {
        host: "smtp.example.org".to_owned(),
        port: 587,
        login: Some(SmtpLogin {
            user: "chronos".to_owned(),
            password: "geheim".to_owned(),
        }),
        from: "chronos@example.org".to_owned(),
        tls: SmtpTls::StartTls,
        ca_file: None,
    };

    assert!(!format!("{config:?}").contains("geheim"));
}

#[test]
fn the_tls_mode_is_parsed_from_its_two_names() {
    assert_eq!(SmtpTls::parse("starttls"), Some(SmtpTls::StartTls));
    assert_eq!(SmtpTls::parse("implicit"), Some(SmtpTls::Implicit));
    assert_eq!(SmtpTls::parse("tls"), None);
    assert_eq!(SmtpTls::default(), SmtpTls::StartTls);
}

mod tls {
    use std::sync::Arc;

    use rcgen::{BasicConstraints, CertificateParams, IsCa, KeyPair};
    use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
    use tokio::io::{AsyncRead, AsyncWrite};
    use tokio_rustls::TlsAcceptor;

    use super::*;

    /// Eine CA und ein von ihr ausgestelltes Serverzertifikat für `localhost`.
    struct Pki {
        ca_pem: String,
        server_der: CertificateDer<'static>,
        server_key: Vec<u8>,
    }

    fn pki() -> Pki {
        let ca_key = KeyPair::generate().unwrap();
        let mut ca_params = CertificateParams::new(Vec::new()).unwrap();
        ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        let ca = ca_params.self_signed(&ca_key).unwrap();
        let issuer = rcgen::Issuer::new(ca_params, ca_key);
        let server_key = KeyPair::generate().unwrap();
        let server = CertificateParams::new(vec!["localhost".to_owned()])
            .unwrap()
            .signed_by(&server_key, &issuer)
            .unwrap();
        Pki {
            ca_pem: ca.pem(),
            server_der: server.der().clone(),
            server_key: server_key.serialize_der(),
        }
    }

    fn acceptor(pki: &Pki) -> TlsAcceptor {
        let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(pki.server_key.clone()));
        let config = rustls::ServerConfig::builder_with_provider(Arc::new(
            rustls::crypto::ring::default_provider(),
        ))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![pki.server_der.clone()], key)
        .unwrap();
        TlsAcceptor::from(Arc::new(config))
    }

    /// Antwortet auf eine SMTP-Sitzung; `true`, wenn die Mail angenommen wurde.
    async fn session<S: AsyncRead + AsyncWrite + Unpin>(stream: S, offer_starttls: bool) -> bool {
        let mut stream = BufReader::new(stream);
        let mut line = String::new();
        let mut in_data = false;
        let mut accepted = false;
        loop {
            line.clear();
            if stream.read_line(&mut line).await.unwrap_or(0) == 0 {
                return accepted;
            }
            let command = line.trim_end().to_ascii_uppercase();
            let reply = if in_data {
                if line == ".\r\n" {
                    in_data = false;
                    accepted = true;
                    "250 queued"
                } else {
                    continue;
                }
            } else if command.starts_with("EHLO") && offer_starttls {
                "250-mock\r\n250 STARTTLS"
            } else if command == "DATA" {
                in_data = true;
                "354 go ahead"
            } else if command == "QUIT" {
                let _ = stream.write_all(b"221 bye\r\n").await;
                return accepted;
            } else {
                "250 ok"
            };
            stream
                .write_all(format!("{reply}\r\n").as_bytes())
                .await
                .unwrap();
        }
    }

    /// Ein SMTP-Server mit TLS für eine Verbindung. Liefert `true`, wenn er eine Mail annahm.
    async fn tls_server(pki: &Pki, mode: SmtpTls) -> (u16, tokio::task::JoinHandle<bool>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let acceptor = acceptor(pki);
        let handle = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            match mode {
                SmtpTls::Implicit => {
                    let Ok(mut tls) = acceptor.accept(stream).await else {
                        return false;
                    };
                    tls.write_all(b"220 mock ready\r\n").await.unwrap();
                    session(tls, false).await
                }
                SmtpTls::StartTls => {
                    stream.write_all(b"220 mock ready\r\n").await.unwrap();
                    let mut plain = BufReader::new(stream);
                    let mut line = String::new();
                    loop {
                        line.clear();
                        if plain.read_line(&mut line).await.unwrap_or(0) == 0 {
                            return false;
                        }
                        let command = line.trim_end().to_ascii_uppercase();
                        if command.starts_with("EHLO") {
                            plain
                                .write_all(b"250-mock\r\n250 STARTTLS\r\n")
                                .await
                                .unwrap();
                        } else if command == "STARTTLS" {
                            plain.write_all(b"220 go ahead\r\n").await.unwrap();
                            break;
                        } else {
                            plain.write_all(b"250 ok\r\n").await.unwrap();
                        }
                    }
                    let Ok(tls) = acceptor.accept(plain.into_inner()).await else {
                        return false;
                    };
                    session(tls, true).await
                }
            }
        });
        (port, handle)
    }

    fn config(host: &str, port: u16, mode: SmtpTls, ca_file: Option<PathBuf>) -> SmtpConfig {
        SmtpConfig {
            host: host.to_owned(),
            port,
            login: None,
            from: "chronos@example.org".to_owned(),
            tls: mode,
            ca_file,
        }
    }

    async fn send(config: &SmtpConfig) -> Result<Outcome, ChannelError> {
        let channel = EmailChannel::new(config, Recording::default()).unwrap();
        channel
            .send(
                &Message {
                    subject: "Betreff".to_owned(),
                    text: "Text".to_owned(),
                    url: "/".to_owned(),
                },
                &Target::Address("anna@example.org".to_owned()),
                &charge(),
            )
            .await
    }

    fn ca_file(dir: &tempfile_dir::Dir, pem: &str) -> PathBuf {
        let path = dir.path().join("ca.crt");
        std::fs::write(&path, pem).unwrap();
        path
    }

    /// Ein Verzeichnis im Temp-Ordner, das beim Verlassen verschwindet.
    mod tempfile_dir {
        use std::path::{Path, PathBuf};

        pub struct Dir(PathBuf);

        impl Dir {
            pub fn new() -> Self {
                let path =
                    std::env::temp_dir().join(format!("chronos-ca-{}", uuid::Uuid::new_v4()));
                std::fs::create_dir_all(&path).unwrap();
                Self(path)
            }

            pub fn path(&self) -> &Path {
                &self.0
            }
        }

        impl Drop for Dir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
    }

    const MODES: [SmtpTls; 2] = [SmtpTls::StartTls, SmtpTls::Implicit];

    #[tokio::test]
    async fn the_configured_ca_makes_both_tls_modes_work() {
        let pki = pki();
        let dir = tempfile_dir::Dir::new();
        for mode in MODES {
            let (port, server) = tls_server(&pki, mode).await;
            let config = config("localhost", port, mode, Some(ca_file(&dir, &pki.ca_pem)));

            assert_eq!(send(&config).await.unwrap(), Outcome::Delivered);
            assert!(server.await.unwrap(), "{mode:?}");
        }
    }

    #[tokio::test]
    async fn without_the_ca_the_certificate_is_not_trusted() {
        let pki = pki();
        for mode in MODES {
            let (port, server) = tls_server(&pki, mode).await;

            let error = send(&config("localhost", port, mode, None))
                .await
                .unwrap_err();

            assert!(error.retryable, "{mode:?}");
            assert!(!server.await.unwrap(), "{mode:?}");
        }
    }

    #[tokio::test]
    async fn a_different_ca_does_not_help() {
        let pki = pki();
        let other = self::pki();
        let dir = tempfile_dir::Dir::new();
        for mode in MODES {
            let (port, server) = tls_server(&pki, mode).await;
            let config = config("localhost", port, mode, Some(ca_file(&dir, &other.ca_pem)));

            assert!(send(&config).await.is_err(), "{mode:?}");
            assert!(!server.await.unwrap(), "{mode:?}");
        }
    }

    #[tokio::test]
    async fn the_host_name_is_still_checked_with_the_ca() {
        let pki = pki();
        let dir = tempfile_dir::Dir::new();
        for mode in MODES {
            let (port, server) = tls_server(&pki, mode).await;
            let config = config("127.0.0.1", port, mode, Some(ca_file(&dir, &pki.ca_pem)));

            assert!(send(&config).await.is_err(), "{mode:?}");
            assert!(!server.await.unwrap(), "{mode:?}");
        }
    }

    #[test]
    fn a_missing_or_certificateless_ca_file_stops_the_channel_with_file_and_reason() {
        let dir = tempfile_dir::Dir::new();
        let missing = dir.path().join("fehlt.crt");
        let error = EmailChannel::new(
            &config("localhost", 587, SmtpTls::StartTls, Some(missing.clone())),
            Recording::default(),
        )
        .err()
        .unwrap()
        .to_string();
        assert!(error.contains(&missing.display().to_string()), "{error}");
        assert!(error.contains("cannot be read"), "{error}");

        for content in ["", "kein Zertifikat\n"] {
            let path = ca_file(&dir, content);
            let error = EmailChannel::new(
                &config("localhost", 587, SmtpTls::Implicit, Some(path.clone())),
                Recording::default(),
            )
            .err()
            .unwrap()
            .to_string();
            assert!(error.contains(&path.display().to_string()), "{error}");
            assert!(error.contains("no valid PEM certificate"), "{error}");
        }
    }
}
