---
name: trial-feature
description: Begleitet den Product Owner bei der Erprobung eines Features auf staging und wertet seine Rückmeldung aus: Wurde das Richtige spezifiziert? Schreibt Akzeptanzkriterien, Wireframes und Tasks nach, legt Folgetasks an und hält Erkenntnisse fest. Verwenden bei "Erprobe Feature #N", "Ich habe #N ausprobiert", "Feedback zu #N" oder nachdem verify-story für die Stories eines Features durch ist.
argument-hint: "<Feature- oder Story-Nummer>"
---

# trial-feature

Schicht 2 der Abnahme: **Haben wir das Richtige spezifiziert?** Der Product Owner (PO) probiert das Feature auf staging aus und meldet im Gespräch, was ihm auffällt. Der Skill ordnet das ein, passt die Spezifikation an und bereitet die Folgearbeit vor. Ob die Umsetzung zur Spezifikation passt, prüft `verify-story`; das sollte vorher durch sein.

## 0. Vorbereitung

1. Feature, Stories und Akzeptanzkriterien lesen, dazu die Berichte von `verify-story` (offene Lücken, „Spezifikation unklar“). Ist `verify-story` nicht gelaufen, dem PO sagen und vorschlagen, es zuerst zu tun.
2. Läuft das Gemergte auf staging? (`gh run list --workflow ci.yml --branch main --limit 3`.) Wenn nicht, warten und melden. (Läufe nur mit Änderungen an `docs/`, `wiki/` o. ä. überspringen `deploy` absichtlich; maßgeblich ist der letzte Lauf mit `deploy`.)
3. **Erprobungsleitfaden** schreiben und dem PO zeigen (im Terminal, kurz):
   - Adresse von staging, Testbenutzer (`user_a`, `user_b`; Zugangsdaten nicht nennen, sie liegen im Passwortmanager).
   - Ein Szenario aus Nutzersicht, in der Reihenfolge, in der ein Mensch das Feature benutzt: anmelden, Hauptweg, Leerzustand, Fehlerfall, zweiter Benutzer, Mobil (320 px), Tastatur.
   - Fragen, die die Spezifikation offen ließ oder die `verify-story` als „unklar“ gesammelt hat, jeweils mit der Annahme, die gebaut wurde („Gebaut wurde: …, passt das?“).
   - Was bewusst **nicht** Teil ist (aus „Nicht Teil dieser Story“), damit das Fehlen davon nicht als Fehler gemeldet wird.

## 1. Rückmeldung aufnehmen

Der PO erzählt frei. Der Agent:
- hört zu und stellt kurze Rückfragen, bis jede Beobachtung klar ist (Was hast du getan? Was hast du erwartet? Warum?),
- spiegelt jede Beobachtung in einem Satz zurück („Du erwartest, dass …“),
- fragt nicht nach Ticketformat und legt nichts an, ohne es vorher zu zeigen.

## 2. Einordnen

Jede Beobachtung bekommt eine Art; Tabelle dem PO zeigen:

| Art | Bedeutung | Folge |
|---|---|---|
| **Annahme falsch** | Das Kriterium beschrieb das Falsche | Akzeptanzkriterium der Story ändern; betroffene Tasks (Wireframe, Operation, Oberfläche) als Delta-Tasks |
| **Lücke** | Etwas fehlt, das zum Nutzerwert gehört | Neue Story im Feature (oder Kriterium, wenn klein) |
| **Verfeinerung / Wunsch** | Besser, aber nicht nötig | Ticket mit Label `follow-up`, Rang legt der PO fest |
| **Widerspruch zu `docs/`** | Anforderung, Modell oder Entscheidung in `docs/` stimmt nicht mehr | Vorschlag nach `wiki/proposals/`; auf ausdrücklichen Auftrag des PO direkt in `docs/` schreiben |
| **Umsetzungsfehler** | Verhalten weicht von dem ab, was die Spezifikation sagt | Kein Fall für diesen Skill: Fehlerticket nach `bug.md`, wie in `verify-story` |

Im Zweifel dem PO die Alternativen vorlegen (Empfehlung zuerst); Entscheidungen mit `AskUserQuestion`, höchstens vier je Runde.

## 3. Spezifikation nachführen

Nach der Bestätigung des PO:
1. **Story** anpassen: Akzeptanzkriterien, „Nicht Teil“, Hinweise. Jede Änderung mit „PO-Rückmeldung nach Erprobung, <Datum>“ kennzeichnen. Abschnitt `## Erkenntnisse` in der Story ergänzen (Beobachtung, Entscheidung, Folge).
2. **Delta-Tasks** und neue Stories anlegen und bereit machen nach dem Skill `plan-feature` (Task-Vorlage, Sub-Issue, „blocked by“, `ready-for-agent` nur bei vollständiger DoR). Gleiches gilt für Wireframes, die sich ändern: eigener Task.
3. `follow-up`-Tickets anlegen (ohne `ready-for-agent`, ohne Rang).
4. `docs/`: Vorschlag oder auf Auftrag direkte Änderung, immer mit Quelle „PO-Rückmeldung nach Erprobung“.
5. Delegieren, was bereit und ohne Blocker ist (`delegate-issue`), den Rest nach dem Ablauf von `plan-feature` Abschnitt 5 nachführen.

## 4. Abschluss

- **Abgenommen**, wenn `verify-story` ohne offene Lücke ist **und** der PO sagt, dass das Feature so gewollt ist. Dann Kommentar am Feature „Abgenommen (PO, <Datum>)“ mit Verweis auf Erkenntnisse und `follow-up`-Tickets. Schließen tut der PO.
- **Nicht abgenommen**: Welche Delta-Tasks fehlen, und nach deren Merge erneut erproben (nur das Geänderte).
- Lernen ins Wiki: Eintrag in `wiki/log/`; wiederkehrende Planungsfehler (zum Beispiel „Berechtigung früh klären“) als Vorschlag, den Skill `plan-feature` zu ergänzen.

## Regeln

- Der PO entscheidet, was als falsch spezifiziert gilt. Der Agent ordnet ein und schlägt vor.
- Nicht mergen, nichts schließen, keinen Code ändern, `docs/` nur auf Auftrag.
- Keine Zugangsdaten nennen oder speichern.
- Beobachtungen immer mit eigenen Worten des PO festhalten (kurzes Zitat im Abschnitt Erkenntnisse), nicht umdeuten.
