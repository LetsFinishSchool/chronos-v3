---
title: Zustellsemantik und Wiederholung in K-003
type: proposal
description: "Höchstens einmal je Kanal, `unknown_outcome`, Wiederholung nach 1/5/30/120 Minuten und E-Mail-Rückfall in K-003 (#323)."
datum: 2026-12-23
betrifft: docs/arc42/08-konzepte/K-003-ereignisse-und-benachrichtigung.md
art: änderung
status: offen
---

## Beobachtung
K-003 nennt „Wiederholung und Idempotenzschlüssel der Zustellung“ als offen. Mit #323 gibt es den Zustelllauf, und er musste beides festlegen (Quellen: Issue #323, `crates/worker/src/delivery.rs`, `crates/domain/src/notifications/delivery.rs`). Der Idempotenzschlüssel `(event_id, recipient, channel)` besteht seit #315.

## Vorschlag
In K-003 den Satz „**Offen:** Wiederholung und Idempotenzschlüssel der Zustellung“ ersetzen durch:

> **Zustellsemantik:** höchstens einmal je Kanal. Idempotenzschlüssel ist (Ereignis, Empfänger, Kanal); der Rückfall auf E-Mail ist eine eigene Zeile mit Verweis auf die ersetzte. Ein Versand, dessen Ausgang unklar ist (der Worker endete, nachdem er die Zeile übernommen hatte), wird **nicht wiederholt**, sondern nach einer Frist (Standard 10 Minuten) als `failed` mit `unknown_outcome` beendet und löst den Rückfall aus: Ein doppelter Push ist schlimmer als ein verspäteter Rückfall.
> **Wiederholung:** nur bei vorübergehenden Fehlern des Kanals, höchstens 5 Versuche mit Wartezeiten von 1, 5, 30 und 120 Minuten; nicht wiederholbare Fehler (zum Beispiel ein abgelaufenes Push-Abo) beenden die Zustellung sofort. Danach gilt `failed`.
> **Rückfall:** Endet Push als `failed` oder `skipped` (kein Abo mehr), entsteht genau eine E-Mail-Zeile, sofern die Person eine bestätigte Adresse hat und es für das Ereignis noch keine E-Mail-Zeile gibt. Ein gescheiterter E-Mail-Versand hat keinen Rückfall.

## Wirkung
Nur K-003 (Text). Code und Tests setzen das bereits um; Werte lassen sich per `CHRONOS_DELIVERY_*` ändern. Die Planung des Budgets bleibt offen.

## Entscheidung (Mensch)
