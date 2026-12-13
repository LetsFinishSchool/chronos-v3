# [2026-12-12] ingest | Issue #188 team.create: Unter-Team anlegen
`team.create` mit `parent_team_id`, neue Sperrfunktion `lock_member_team_shared` (`FOR SHARE`) in `membership.rs`; Seite `code/teams-und-mitgliedschaften.md` ergänzt. Gegenprobe der Sperre per Test mit offener Löschtransaktion. Eigener Postgres-Container auf Port 54333, da 54329 von einem anderen Worktree belegt war.
