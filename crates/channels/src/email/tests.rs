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
