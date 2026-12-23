# [2026-12-23] ingest | #404 doppelte Migrationsversion
`session_id_token` von `20261223000000` nach `20261223120000` verschoben (zwei Migrationen mit gleicher Version machten `main` rot); geprüft auf frischer und auf schon bis `notification_delivery` migrierter Datenbank. Vorschlag für eine CI-Prüfung in `wiki/proposals/`. Hinweis: Die Log-Zeile von #381 nennt noch die alte Version.
