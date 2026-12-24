# [2026-12-24] ingest | #457 S53 ohne Vererbung zwischen Teams

PO-Entscheidung (Kommentar an #457): Mitgliedschaft gilt nur im eigenen Team. Wireframe S53 angepasst: Zeilen „über Unter-Team“, geerbte Einträge, die Ansicht „Mitglied eines Unter-Teams sieht das Oberteam“ und die zwei Dialogvarianten „bleibt über Unter-Team“ entfallen; jeder Eintrag ist entfernbar.
- Folge für den Bestand (laut PO eigener Task und Freigabe nötig): Vererbung in `crates/domain/src/teams/membership.rs`, K-002 und M-002 in `docs/` stimmen nicht mehr; Wiki-Seiten `code/teams-und-mitgliedschaften.md` beschreiben noch die alte Regel.
- Kein Vorschlag von mir an `docs/`; der PO hat den Folgetask angekündigt.
