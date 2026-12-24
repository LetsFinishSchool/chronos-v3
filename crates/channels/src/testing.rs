//! Testhilfen für Tests, die einen SMTP-Relay brauchen (Feature `test-support`): ein Klartext-Server
//! und ein Kanal, der ihn ohne TLS erreicht. Nie im Produktivpfad.

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;

/// Antworten des Mock-Servers auf `RCPT TO` und das Ende der Daten.
#[derive(Clone, Copy)]
pub struct Script {
    pub rcpt: &'static str,
    pub data_end: &'static str,
}

pub const ACCEPT: Script = Script {
    rcpt: "250 ok",
    data_end: "250 queued",
};

/// Ein einfacher SMTP-Server für eine Verbindung; liefert die empfangene Mail zurück.
pub async fn mock_server(script: Script) -> (u16, tokio::task::JoinHandle<String>) {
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
