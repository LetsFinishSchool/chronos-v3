# [2026-12-24] ingest | #412 Operation appointment.restore

`code/termine.md` um Wiederherstellen (Frist, Teamsperre, Verlauf mit `bundle_id`, Tests mit festgehaltener Transaktion) ergänzt. Stolpersteine auf `main`: doppelte Migrationsversion `20261223000002` und fehlendes `bundle_id` in sechs `Change`-Aufrufen.
