# [2026-12-24] ingest | Issue #478 (Worker meldet den E-Mail-Kanal nicht an)

`drop(email)` in `crates/chronos/src/main.rs` verwarf den gebauten E-Mail-Kanal; `delivery_channels` meldet jetzt jeden gebauten Kanal an. Testhilfen (Mock-SMTP, Klartextkanal) liegen im Feature `test-support` von `chronos-channels`. `wiki/code/zustellung.md` ergänzt.
