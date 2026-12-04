# [2026-11-27] ingest | #102 LogConsumer im Prozess verdrahtet
Auf Rückmeldung des Stop-Hooks: `CHRONOS_WORKER_LOG_EVENTS` (kommagetrennt) registriert den `LogConsumer` in `chronos worker`; `tests/cli.rs` belegt im echten Prozess „outbox event received“ mit derselben Korrelations-ID. Die frühere Notiz „LogConsumer bewusst unverdrahtet“ ist damit überholt.
