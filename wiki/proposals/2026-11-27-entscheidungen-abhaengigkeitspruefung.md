---
title: Entscheidungen aus der Abhängigkeitsprüfung zu RM-001
datum: 2026-11-27
betrifft: docs/req42/12-risiken-annahmen/RA-008-offene-fragen.md, docs/arc42/08-konzepte/K-010-datenuebernahme.md, docs/req42/05-modelle/M-005-migrationsabbildung.md
art: änderung
status: offen   # Mensch setzt: angenommen | abgelehnt | zurückgestellt
---

## Beobachtung
Die Product-Owner-Entscheidungen vom 2026-11-27 (Prüfung der „blocked by“-Beziehungen unter #1, Tickets #128–#143) sind bisher nur in Tickets festgehalten und fehlen in `docs/`.

## Vorschlag
- **Backup (RA-008, QA-006):** Hetzner Object Storage als S3-kompatibler EU-Speicher; clientseitige Verschlüsselung mit restic oder kopia; Schlüssel im Cluster-Secret plus Offline-Kopie beim Product Owner. Offen: AV-Vertrag und Konditionen (#141).
- **Push-Geräteabos (K-010, M-005):** werden bei der Übernahme verworfen, Nutzer melden sich neu an („Geräteabos optional“ entfällt).
- **Terminnachrichten (K-010):** Tabelle und Migration in RM-001, Operationen und Oberfläche mit F-010 in RM-005 (#138).
- **Externe ohne Konto (Story #23):** E-Mail bei hinterlegter Adresse, Web Push nur mit eigenem Abo auf dem Gerät; „Offen (?)“ in req42 streichen.
- **Termin löschen:** eigene Story (#143) unter F-003; `ticket-typen`/Backlog-README bei Bedarf ergänzen.

## Wirkung
RA-008 verliert die Frage zum Backup-Ziel; K-010 und M-005 verlieren „Geräteabos optional“. Tickets sind bereits angepasst (#23, #30, #43, #45, #47, #48, #138, #141).

## Entscheidung (Mensch)
