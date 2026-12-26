---
title: ADR-008: ID-Token verschlüsselt in der Sitzung halten
type: proposal
description: "ID-Token verschlüsselt halten, für `id_token_hint` beim Logout (#381)."
datum: 2026-12-23
betrifft: docs/arc42/09-entscheidungen/ADR-008-sitzung-und-gast-identitaet.md
art: änderung
status: offen   # Mensch setzt: angenommen | abgelehnt | zurückgestellt
---

## Beobachtung
Ohne `id_token_hint` fragt Keycloak beim Logout „Do you want to log out?“ und beendet seine Sitzung erst nach einem Klick (Bericht an #29). Entscheidung des PO (2026-12-23): ID-Token speichern und als `id_token_hint` schicken (OIDC RP-initiated Logout). Umgesetzt in #381: `session.id_token_ciphertext`/`id_token_nonce`, gleicher Schlüssel und gleiche zugehörigen Daten wie das Refresh-Token (Code: `crates/core/src/session/`).

## Vorschlag
In ADR-008 Abschnitt 1, bei der Speicherung des Refresh-Tokens ergänzen: „Auch das ID-Token der Keycloak-Sitzung wird verschlüsselt in der Sitzung gehalten (gleicher Schlüssel und Schlüsselkennung, bei jeder Erneuerung aktualisiert, wenn die Antwort eines enthält) und beim Logout als `id_token_hint` mitgeschickt.“ Im Abschnitt Risiken: Ein Leck von Datenbank und Schlüssel gibt zusätzlich ein ID-Token preis (enthält Name und Rollen).

## Wirkung
Der Logout mit `id_token_hint` folgt in einem eigenen Ticket. Keine weitere Änderung an Tickets oder Tests.

## Entscheidung (Mensch)
