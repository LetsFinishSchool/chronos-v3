# [2026-12-23] ingest | #138 Datenmodell für Terminnachrichten

Tabelle `message` und Modul `messages` angelegt (Seite `code/nachrichten.md`). `event_id` ist `bigint` (wie `outbox.id`), die Bereinigung löscht Nachrichten mit dem Termin. Lokal: Port 54329 war von einem anderen Worktree belegt, eigener Container über eine Compose-Override-Datei mit anderem Port und `shm_size: 256m`.
