---
title: Rolle „Betreiber“ in M-002 und K-002
type: proposal
description: "Rolle „Betreiber“ (Kosten einsehen) in M-002 und K-002 ergänzen (#317)."
datum: 2026-12-18
betrifft: docs/req42/ (M-002), docs/arc42/08-konzepte/ (K-002)
art: änderung
status: offen
---

## Beobachtung
Mit #317 kennt der Operationsrahmen eine Person mit Betreiber-Merkmal (`Scope::Operator`). Das PO hat am 2026-12-18 festgelegt, dass nur der Betreiber (Keycloak-Rolle) die Kosten sieht. M-002 und K-002 kennen die Rolle „Betreiber“ nicht.

## Vorschlag
In M-002 (Rollenmodell) und K-002 (Berechtigungen) die Rolle „Betreiber“ ergänzen: eine Person mit Keycloak-Rolle, die Kosten einsehen darf; kein Gast und keine Regel kann Betreiber sein. Bereichsprüfung wie bei übrigen Bereichen, Ablehnung als `not_found`. Genauer Wortlaut liegt beim PO.

## Wirkung
Anforderungen und Berechtigungskonzept stimmen mit dem Code überein; Folgetasks (#320 Login-Pfad, Kostenoperationen) können sich darauf berufen.

## Entscheidung (Mensch)
