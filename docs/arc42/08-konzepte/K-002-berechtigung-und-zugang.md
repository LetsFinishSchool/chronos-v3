---
title: K-002 Berechtigung und Zugang
status: freigegeben
freigegeben-am: 2026-11-24
freigegeben-von: Product Owner
quellen: [req42 M-002, FA-001, FA-002, FA-011, QA-007, RA-004, RA-007]
---

# K-002: Berechtigung und Zugang

**Vorgaben** ([M-002](../../req42/05-modelle/M-002-berechtigungen.md)):

- Alle Mitglieder eines Teams sind gleichberechtigt; **Labels geben keine Rechte**.
- Es gibt **keine Vererbung** der Mitgliedschaft zwischen Teams: Sie gilt nur für das Team selbst, auch die Gast-Mitgliedschaft. Mitglied eines Unter-Teams kann nur werden, wer Mitglied des Oberteams ist (Voraussetzung statt Vererbung); ausgenommen sind Gäste über einen Gast-Link. Direkt hinzugefügt wird nur zu Unter-Teams, zu Wurzel-Teams nur per Einladungslink.
- „Nur die Person selbst“ ändert: eigene Antwort, Einstellungen, Feed-Link.
- Der Assistent handelt ausschließlich mit den Rechten der angemeldeten Person ([FA-015](https://github.com/LetsFinishSchool/chronos-v3/issues/80)).
- Der Missbrauchsschutz ist nicht Einschränkung, sondern Nachvollziehbarkeit: Verlauf, Benachrichtigung der Betroffenen, Wiederherstellung gelöschter Objekte ([K-004](K-004-aenderungsverlauf-und-rueckgaengig.md)).

**Zugangsarten:**

| Art | Wirkung | Eigenschaften |
|---|---|---|
| Konto über Keycloak | volle Funktion | keine Passwörter in Chronos; Sitzung läuft für aktive Personen nicht sichtbar ab |
| Team-Einladungslink | Beitritt mit Konto (volles Mitglied) **oder** Gast ohne Konto | gilt 30 Tage, vorher widerrufbar, nicht erratbar; für ein Unter-Team nur der Gast-Link, ein Beitritt mit Konto wird abgelehnt |
| Termin-Gastlink | Gast sieht die ganze Terminseite, darf nur lesen und die eigene Antwort (später Nachrichten) setzen | gilt bis Terminende + 30 Tage, widerrufbar |
| Kalender-Feed-Token | Lesezugriff auf den persönlichen Feed | erneuerbar, alter Token sofort ungültig |

**Links und Gäste (PO 2026-12-23 bis 2026-12-25, [F-002](https://github.com/LetsFinishSchool/chronos-v3/issues/49)):**

- **Link-Token** liegen nur als Hash in der Datenbank. Der Link ist nur beim Erzeugen sichtbar. Je Ziel (Team, Termin) sind mehrere Links gleichzeitig möglich.
- **Gastdaten** bleiben bei Termin-Gästen, bis der Termin stattgefunden hat, bei Team-Gästen, bis der Team-Link nicht mehr gilt. Danach werden Name, Cookie, Rückkehr-Link, E-Mail-Adresse und Push-Abos anonymisiert; Cookie und Rückkehr-Link enden damit vor der in [ADR-008](../09-entscheidungen/ADR-008-sitzung-und-gast-identitaet.md) genannten Obergrenze (Terminende + 30 Tage). Antworten und Verlauf bleiben.
- **Benachrichtigungen für Gäste:** Gäste können freiwillig eine E-Mail-Adresse hinterlegen und Web Push auf ihrem Gerät erlauben. Beides ist nur das eigene Abo, nie stellvertretend und nie für andere sichtbar ([M-004](../../req42/05-modelle/M-004-benachrichtigungsmatrix.md)).
- **Konto nach `guest.claim`:** Bei einem Team-Link wird das Konto Mitglied des Teams. Bei einem Termin-Gastlink hat das Konto Zugang nur zu diesem Termin (lesen, eigene Antwort setzen), nicht zum Team, bis Terminende + 30 Tage.
- **Bestehendes Konto verbinden (PO 2026-12-25):** Ein Gast kann auch ein bestehendes Konto verbinden. Wer mit Konto über einen Termin-Gastlink eingeladen wird, kann den Termin seinem Konto hinzufügen, auch ohne vorherige Gast-Antwort. Das Konto bleibt dabei in der Gast-Rolle: kein Mitglied, nur Zugang zu diesem Termin (lesen, eigene Antwort setzen), bis Terminende + 30 Tage.

**Architekturfolge:** Die Berechtigungsprüfung liegt an **einer** Stelle in der Operationsschicht, damit UI und Assistent nicht unterschiedlich prüfen und ein späteres Rollenmodell nachrüstbar bleibt ([RA-001](../../req42/12-risiken-annahmen/RA-001-zielgruppe-sind-leitungsteams.md)). Zugangstoken sind für Skripte der Seite nicht lesbar; Link-Token liegen im Fragment der Adresse und in der Datenbank nur als Hash ([ADR-007](../09-entscheidungen/ADR-007-frontend-spa-svelte.md), [ADR-008](../09-entscheidungen/ADR-008-sitzung-und-gast-identitaet.md)) ([QA-007](../../req42/06-qualitaet/QA-007-sicherheit-und-datenschutz.md)).

**Geltungsbereich als Ort der Prüfung ([ADR-005](../09-entscheidungen/ADR-005-operationsschicht.md)):** Jede Operation beschreibt ihren Geltungsbereich (Team, Termin, Person, Gastlink, Feed, Import), abgeleitet aus den Parametern. Der **Rahmen** der Operationsschicht prüft ihn vor der Fachlogik anhand der Akteur-Art (Person, Assistent im Auftrag von Person, Regel, Gast, Import) und reicht einen geprüften Kontext weiter, den nur der Rahmen erzeugen kann. Die Fachlogik prüft nicht selbst. Sonderfälle haben eigene Bereichsarten: der Gast gilt nur für seinen Gastlink (die Operation `guest.claim` überträgt sein Handeln bei der Registrierung auf das Konto), der Feed liest nur, der Import hat eine eigene Art.

**Entschieden (PO 2026-11-24, [ADR-008](../09-entscheidungen/ADR-008-sitzung-und-gast-identitaet.md), freigegeben):** Sitzung als BFF mit Refresh-Heartbeat (6 Stunden) und Back-Channel-Logout; Link-Token im Fragment der Adresse ([ADR-007](../09-entscheidungen/ADR-007-frontend-spa-svelte.md)). **Gast (PO 2026-11-24):** Cookie plus persönlicher Rückkehr-Link. Sitzungsdauern: 30 Tage Leerlauf, 180 Tage Höchstdauer in Keycloak, 7 Tage Leerlauf in Keycloak.
