---
title: M-004 um „Team verlassen“ und die Meldung an die übrigen Mitglieder ergänzen
type: proposal
description: "M-004 um „Team verlassen“ und die Meldung an die übrigen Mitglieder ergänzen."
datum: 2026-12-25
betrifft: docs/req42/05-modelle/M-004-benachrichtigungsmatrix.md
art: änderung
status: offen
---

## Beobachtung
M-004 kennt „Zu Team hinzugefügt“ und „Aus Team entfernt“ (betroffene Person), aber nicht „Team verlassen“ und nicht die Meldung an die übrigen Mitglieder. Task #462 setzt beides als Annahme der Planung um (Quelle: Issue #462, `crates/domain/src/notifications/members.rs`).

## Vorschlag
Zeilen in M-004 ergänzen:
- „Aus Team entfernt“: Empfänger die entfernte Person und die übrigen direkten Mitglieder des Teams, nicht die entfernende Person.
- „Team verlassen“: Empfänger die übrigen direkten Mitglieder.
- Gäste sind nie Empfänger; Mitglieder gelten ohne Vererbung zwischen Teams (Entscheidung PO 2026-12-24).

## Wirkung
Keine Codeänderung, wenn der PO die Annahme bestätigt; sonst Anpassung der Empfänger in `members.rs` und der Tests `notification_members.rs`.

## Entscheidung (Mensch)
