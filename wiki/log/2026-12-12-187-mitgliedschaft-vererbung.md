# [2026-12-12] ingest | Issue #187 Mitgliedschaft nach oben vererben

Neues Modul `teams/membership.rs` mit `is_member`, `lock_member_team` und `teams_of` (Vererbung nach oben für Personen, nicht für Gäste, gelöschte Teams zählen nicht). Stolperstein: `sqlx::query!` expandiert `macro_rules!` in `concat!` nicht, daher prüft `lock_member_team` in zwei Anweisungen (erst Mitgliedschaft, dann Sperre). Seite `code/teams-und-mitgliedschaften.md` und Index ergänzt.
