# [2026-12-24] ingest | Issue #481 Mitgliedschaft nicht mehr zwischen Teams vererben

`is_member`/`teams_of` prüfen nur die eigene Zeile, `members_of_inherited` wurde zu `person_members_of`, `team.list` und `response.summary` ohne Rekursion. Seiten angepasst: `code/teams-und-mitgliedschaften.md`, `termine.md`, `antworten.md`, `zustellung.md`, `aenderungsverlauf-lesen.md`, Hinweise in `wireframes.md` und `frontend.md`. Stolperstein: Ein Grep nach `is_member|teams_of|lock_member_team` findet `members_of_inherited` nicht, auch nach „inherit“ suchen.
