---
title: CI-Prüfung auf doppelte Migrationsversionen
datum: 2026-12-23
betrifft: .github/workflows/ci.yml (kein docs/-Kapitel)
art: neu
status: offen
---

## Beobachtung
#323 und #381 legten beide eine Migration mit Version `20261223000000` an. Jeder PR war auf seinem Branch grün, nach dem Merge scheiterten `Tests`, `sqlx offline` und `Frontend` auf `main` und in allen offenen PRs (#404).

## Vorschlag
Im Job `Änderungen` (oder einem eigenen Schritt) prüfen, dass die Versionspräfixe eindeutig sind: `ls crates/chronos/migrations | cut -c1-14 | sort | uniq -d` darf nichts ausgeben. Der Schritt fällt nur im PR nach dem Rebase auf `main` auf, nicht bei zwei parallelen PRs vor dem ersten Merge. Eine Merge-Queue oder „Branch muss aktuell sein“ würde die Lücke ganz schließen.

## Wirkung
Eine Zeile CI; kein Einfluss auf Code. Zwei parallele PRs bleiben bis zum ersten Merge weiter grün.

## Entscheidung (Mensch)
