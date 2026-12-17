---
title: Art „Frist/Marke“ ist intern – Story 239 und S14 anpassen
datum: 2026-12-15
betrifft: Story 239 (Akzeptanzkriterien), designs/wireframes/S14-termin-anlegen, docs/req42/08-terminologie/glossar.md
art: änderung
status: offen   # Mensch setzt: angenommen | abgelehnt | zurückgestellt
---

## Beobachtung
Der Product Owner hat in der Session zu Task 269 (2026-12-15) entschieden: „Frist/Marke ist nur ein internes
Konzept, das nicht im UI sichtbar sein soll.“ Die Terminliste zeigt deshalb kein Abzeichen für die Art; ein
Zeitpunkt erscheint als „23:59 Uhr“, ein Treffen als Zeitbereich „19:00 – 21:00 Uhr“.

Dem stehen entgegen:
- Story 239, Akzeptanzkriterium 3: „Jeder Eintrag zeigt Titel, **Art**, Team, Beginn …“.
- Wireframe S14 (Dialog „Termin anlegen“, Task 130): Radiogruppe „Treffen“ / „Frist oder Marke“.
- Wireframe S239-termine-ansehen (Detail): Zeile „Treffen · Team“ bzw. „Frist/Marke · Team“. Erledigt mit
  Task 270: Das Detail heißt jetzt S239-termin-detail und zeigt über dem Titel nur noch das Team.
- Glossar (`docs/req42/08-terminologie/glossar.md`): Begriff „Frist/Marke“ als Art eines Termins. Als
  Fachbegriff bleibt er richtig; nur die Oberfläche soll ihn nicht zeigen.

## Vorschlag
1. Story 239, Kriterium 3: „Jeder Eintrag zeigt Titel, Team, Zeit (bei Treffen Beginn und Ende, sonst den
   Zeitpunkt) und Ort. Die Art ist an der Zeitangabe erkennbar, ein Abzeichen gibt es nicht.“
2. Glossar, Zeile „Frist/Marke“: Zusatz „interner Begriff, erscheint nicht in der Oberfläche“.
3. Für S14 und das Detail (#270) klären, wie die Person beim Anlegen zwischen Zeitbereich und Zeitpunkt wählt,
   ohne das Wort „Frist/Marke“ (etwa „Mit Ende“ / „Nur Zeitpunkt“). Das ist eine Gestaltungsfrage für einen
   eigenen Task, nicht Teil von #269.

## Wirkung
Story 239 und gegebenenfalls Story 14 werden angepasst (Ticket-Text, kein `docs/`-Kapitel außer dem Glossar).
#245 (Frontend Terminliste) braucht keinen Übersetzungsschlüssel für die Art in der Liste. S14 und der Dialog
im Code bekommen einen Folge-Task, sobald der PO die Beschriftung festlegt.

## Entscheidung (Mensch)
