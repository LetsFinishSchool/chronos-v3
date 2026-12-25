---
id: M-002
title: Berechtigungen
status: freigegeben
freigegeben-am: 2026-11-24
freigegeben-von: Product Owner
typ: modell
quellen: [Gespräch mit dem Product Owner 2026-11-20, Entscheidung des Product Owners 2026-12-11 zu Ticket #8]
verknuepft: [F-001, F-002]
---

# M-002: Berechtigungen

Alle Mitglieder eines Teams sind gleichberechtigt. Labels ([F-007](https://github.com/LetsFinishSchool/chronos-v3/issues/66)) geben keine Rechte.

| Aktion | Wer |
|---|---|
| Team, Termine, Veranstaltungen, Terminfindungen des Teams lesen, anlegen, ändern, absagen | jedes Mitglied des Teams |
| Mitglieder einladen, Einladungslink erzeugen/widerrufen | jedes Mitglied |
| Mitglieder entfernen, Team löschen | jedes Mitglied; jede Änderung steht mit Akteur im Änderungsverlauf; das letzte Mitglied kann nicht entfernt werden (Team löschen ist möglich) |
| Team verlassen | jedes Mitglied selbst, außer dem letzten Mitglied |
| Mitglied zu einem Unter-Team hinzufügen | jedes Mitglied des Unter-Teams; nur Personen, die Mitglied des Oberteams sind |
| Unter-Team anlegen | jedes Mitglied des übergeordneten Teams |
| Auf Termin antworten, Nachricht schreiben | eingeladene Mitglieder; Gäste mit gültigem Link nur die eigene Antwort, Nachrichten später |
| Eigene Antwort, Einstellungen, Feed-Link ändern | nur die Person selbst |

**Keine Vererbung:** Zwischen Teams wird Mitgliedschaft nicht vererbt, weder nach oben noch nach unten. Sie gilt nur für das Team selbst, auch die Gast-Mitgliedschaft über Einladungslink. Stattdessen gilt eine **Voraussetzung**: Wer Mitglied eines Unter-Teams werden will, muss Mitglied des Oberteams sein. Ausnahme sind Gäste über einen Gast-Link, sie brauchen keine Mitgliedschaft im Oberteam.

**Hinzufügen:** Personen werden direkt nur zu Unter-Teams hinzugefügt (Voraussetzung: Mitglied des Oberteams). Zu Wurzel-Teams kommen Personen nur per Einladungslink.

**Mitgliederliste:** Sie zeigt nur die direkten Mitglieder und die Team-Gäste. Jeder Eintrag ist entfernbar, außer dem letzten Mitglied.

**Sichtbarkeit von Unter-Teams:** Mitglieder eines Teams sehen im Team-Baum zusätzlich Namen und Platz aller Unter-Teams beliebiger Tiefe, auch wenn sie dort nicht Mitglied sind. Weitere Inhalte (Termine, Mitglieder, Veranstaltungen) und alle Aktionen bleiben den Mitgliedern des jeweiligen Teams vorbehalten. Gäste sehen nur das Team, für das sie eingeladen wurden.

**Missbrauchsschutz:** Weil alle alles dürfen, gibt es einen Änderungsverlauf und Benachrichtigung bei Entfernen/Absagen ([RA-004](../12-risiken-annahmen/RA-004-gleichberechtigung-und-versehentliche-aenderungen.md), [QA-002](../06-qualitaet/QA-002-nachvollziehbarkeit.md)).
