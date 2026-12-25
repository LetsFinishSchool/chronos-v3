# [2026-12-24] ingest | #454 Wireframe Einladungslink verwalten und Beitrittsseite (S52)

Wireframe `S52-einladungslink-beitritt` (Generator, Excalidraw, SVG) für Story 52: Abschnitt „Einladungslinks“ auf der Team-Seite mit Dialogen „Neuer Link“ und „Link widerrufen“, dazu die Beitrittsseite `/beitreten#token`. Keine neue S105-Komponente, keine neuen Tokens. Seite `code/wireframes.md` ergänzt.
- Ticket-Satz „volles Mitglied (inklusive Unter-Teams)“ ist durch die PO-Entscheidung „keine Vererbung“ (Kommentar an #49) überholt; Wireframe folgt dem Kommentar.
- Offen für den PO: Gäste verlieren bei Ablauf oder Widerruf den Zugang; Token über die Anmeldung hinweg (sessionStorage); Gast-Rahmen auch für Angemeldete. Fehlendes Symbol `log-in`.
- Kein Vorschlag an `docs/` nötig.
- Geprüft: `check.py` grün, zweiter Lauf ohne Diff, SVG mit `rsvg-convert` angesehen.
