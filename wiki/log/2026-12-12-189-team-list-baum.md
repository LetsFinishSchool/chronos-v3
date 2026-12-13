# [2026-12-12] ingest | Issue #189 team.list: Team-Baum mit Mitglied-Kennzeichen

`team.list` liefert eine flache Liste in Tiefensuche-Reihenfolge mit `parent_team_id` und `member`; zwei Abfragen (`teams_of`, dann `forest_of`). Stolperstein: `#[schemars(required)]` auf `Option<T>` lässt das `null` im Schema fallen, daher `schema_with`. Vorschlag `wiki/proposals/2026-12-11-unter-teams-namen-sichtbar.md` (M-002 um Namen von Unter-Teams). Seite `code/teams-und-mitgliedschaften.md` und Index angepasst.
