# [2026-12-24] ingest | #396 Frontend: Kanäle je Ereignisart im Profil ein- und ausschalten

Karte „Meldungen je Ereignis“ (`NotificationPreferences.svelte`) nach Wireframe S25, Client-Schicht `preferences.ts`, Texte de/en, E2E und axe bei 320/768/1280 px. `code/frontend.md` ergänzt.
- Beobachtung: Die Liste folgt der Serverreihenfolge (nach Namen), der Wireframe zeigt die Reihenfolge Einladung, geändert, abgesagt. Bei Bedarf eigener Task.
- Beobachtung: `main` baute zeitweise nicht (`bundle_id` fehlt in `Change` in `messages/*`, `notification_preferences/operations.rs`, `confirmation.rs`); E2E lief lokal gegen einen Ersatz-Server für das statische Frontend.
