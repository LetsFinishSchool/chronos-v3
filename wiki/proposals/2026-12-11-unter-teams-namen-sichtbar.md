---
title: Namen von Unter-Teams ohne Mitgliedschaft sichtbar
datum: 2026-12-11
betrifft: docs/req42/05-modelle/M-002-berechtigungen.md
art: änderung
status: angenommen   # Mensch setzt: angenommen | abgelehnt | zurückgestellt
---

## Beobachtung
Entscheidung des Product Owners (2026-12-11, Issue #189): `team.list` zeigt neben den Teams mit Mitgliedschaft (direkt oder nach oben geerbt) auch **alle lebenden Unter-Teams** davon in beliebiger Tiefe, selbst wenn die Person dort kein Mitglied ist. M-002 gibt Mitgliedern Lesezugriff nur auf Teams, in denen sie Mitglied sind; die Namen von Unter-Teams ohne Mitgliedschaft waren bisher nicht gedeckt.

## Vorschlag
In M-002 festhalten: Mitglieder eines Teams kennen **Name und Platz im Baum** aller Unter-Teams beliebiger Tiefe, auch ohne eigene Mitgliedschaft dort. Alles Weitere (Termine, Mitglieder, Einstellungen) bleibt den Mitgliedern des jeweiligen Unter-Teams vorbehalten. Gäste sehen weiterhin nur das konkrete Team.

## Wirkung
`team.list` (#189) liefert `parent_team_id` und `member`; das Frontend (#190) zeigt Unter-Teams ohne Mitgliedschaft als „Nicht Mitglied“ (Wireframe S10). Termine der Unter-Teams sind nicht Teil dieser Erweiterung.

## Entscheidung (Mensch)
Angenommen und in M-002 umgesetzt (Abschnitt „Sichtbarkeit von Unter-Teams“, #214).
