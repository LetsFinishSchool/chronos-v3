---
title: Glossar
status: freigegeben
freigegeben-am: 2026-11-24
freigegeben-von: Product Owner
---

# Glossar

Maßgebliche Liste der Fachbegriffe (Begriffe deutsch, Oberfläche deutsch/englisch; Code-Namen englisch, Zuordnung in der Spalte rechts, soweit festgelegt). Das arc42-Glossar verweist hierher.

| Begriff | Bedeutung | Code-Name (?) |
|---|---|---|
| Jugendverband | Träger; Organisation, die Veranstaltungen ausrichtet | – |
| Leitungsteam | Ehrenamtliche, die die Arbeit des Verbands tragen; Zielgruppe | – |
| Team | Gruppe von Mitgliedern; kann Unter-Teams enthalten (beliebig tief) | `team` |
| Unter-Team | Team innerhalb eines Teams | `team` (parent) |
| Mitglied | Person in einem Team; alle gleichberechtigt | `member` |
| Label | Frei benannte Rolle/Aufgabe, mehrfach je Person, für genau einen Bereich | `label` |
| Veranstaltung | Öffentliche, vom Verband ausgerichtete Veranstaltung; bündelt interne Termine | `occasion` |
| Termin | Interner Zeitpunkt oder Zeitraum eines Teams; Art Treffen oder Frist/Marke | `appointment` |
| Treffen | Termin mit Rückmeldung | – |
| Frist/Marke | Termin ohne Rückmeldung, z. B. Anmeldestart/-schluss. Interner Begriff, erscheint nicht in der Oberfläche (dort „Nur Zeitpunkt“ im Gegensatz zu „Mit Ende“) | – |
| Rückmeldung | Antwort: zugesagt, abgesagt, zeitweise, offen | `response` |
| Zeitweise | Teilnahme nur für einen Teil des Termins | – |
| Terminfindung | Abstimmung über mehrere Terminvorschläge | `poll` |
| Einladungslink | URL mit Token für einen Termin oder ein Team; gibt Zugang ohne Konto, der Team-Link erlaubt auch den Beitritt mit Konto | `invite link` |
| Gast | Person ohne Konto, die über einen Link antwortet | `guest` |
| Benachrichtigung | Meldung zu einem Ereignis über einen Kanal | `notification` |
| Kanal | Web Push, E-Mail, optional Messenger | `channel` |
| Ereignis | Fachliches Vorkommnis mit Auslöser, das Benachrichtigungen erzeugt | `event` |
| Kalender-Feed | Persönlicher webcal-Abruf der Termine | `feed` |
