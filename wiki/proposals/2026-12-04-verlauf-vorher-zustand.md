---
title: Vorher-Zustand im Änderungsverlauf
datum: 2026-12-04
betrifft: docs/arc42/08-konzepte/K-004-aenderungsverlauf-und-rueckgaengig.md
art: widerspruch
status: angenommen
---

## Beobachtung
K-004 sagt: „Ein Vorher-Zustand wird nicht gespeichert“ und „eine neue Fachfunktion muss keinen Vorher-Zustand angeben“. Das Ticket #94 (`team.rename`) verlangt dagegen einen Verlaufseintrag mit dem Vorher-Zustand (altem Namen) und nennt K-004 als Quelle. Der Operationsrahmen (#101, `crates/core/src/frame.rs`, Migration `20261125010000_operation_frame.sql`) speichert `previous_state` bereits; `Change::new_state` dient nur der Vorschau des Probelaufs und wird nicht gespeichert.

Das Kriterium „Verlaufseintrag mit altem und neuem Namen“ ist damit nicht wörtlich erfüllbar: Der Verlauf kennt nur den alten Namen, der neue steht in der Teamzeile und im Ereignis `team.renamed` (`previous_name`, `name`).

## Vorschlag
K-004 anpassen: Der Verlauf hält den Zustand vor der Änderung (`previous_state`), soweit eine Operation ihn meldet; Wiederherstellung früherer Werte (F-017) baut darauf auf. Offen für den Product Owner: Soll der Verlauf zusätzlich den Nachher-Zustand speichern (neue Spalte), damit Einträge ohne Verknüpfung mit späteren Einträgen lesbar sind?

## Wirkung
Ohne Änderung widersprechen Ticket und Rahmen dem Konzepttext. Ein Nachher-Zustand bräuchte eine Migration und Anpassung von `Frame` und `Change` (eigener Task).

## Entscheidung (Mensch)
2026-12-06 (Product Owner): K-004 und Ticket #94 angepasst, der Verlauf speichert keinen Vorher-Zustand; Spalte `history.previous_state` entfernt (#173). Der Nachher-Zustand wird ebenfalls nicht gespeichert.
