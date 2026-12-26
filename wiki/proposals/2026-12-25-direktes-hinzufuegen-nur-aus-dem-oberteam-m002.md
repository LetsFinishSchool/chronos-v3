---
title: Direktes Hinzufügen zu Unter-Teams nur aus dem Oberteam (M-002)
type: proposal
description: "M-002 um die Regel für `team.add_member` ergänzen (#460)."
datum: 2026-12-25
betrifft: docs/req42/05-modelle/M-002-berechtigungen.md
art: änderung
status: offen
---

## Beobachtung
Task #460 setzt die PO-Regel vom 2026-12-24 um: Personen mit Konto kommen in ein Unter-Team durch direktes Hinzufügen, und nur, wenn sie Mitglied des direkten Oberteams sind. M-002 nennt diese Regel nicht. Umgesetzt in `crates/domain/src/teams/add_member.rs` (`team.add_candidates`, `team.add_member`).

## Vorschlag
In M-002 ergänzen: „Direktes Hinzufügen gibt es nur für Unter-Teams. Hinzugefügt werden können nur Personen mit Konto, die Mitglied des direkten Oberteams sind (keine Gäste, keine Mitglieder nur eines weiter entfernten Teams). Die hinzufügende Person muss selbst eigenes Mitglied des Unter-Teams sein. Wurzel-Teams bekommen Mitglieder nur über einen Link.“

## Wirkung
Anforderungen und Code stimmen überein; die Oberfläche zum Hinzufügen (#461) und die Benachrichtigung (#462) können sich darauf berufen.

## Entscheidung (Mensch)
