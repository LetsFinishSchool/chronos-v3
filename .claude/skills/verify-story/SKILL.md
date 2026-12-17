---
name: verify-story
description: Prüft nach dem Merge der Tasks einer Story automatisch, ob genau das umgesetzt wurde, was die Akzeptanzkriterien verlangen (Beleg je Kriterium: Test oder Lauf auf staging mit Playwright), meldet Lücken als Tickets und berichtet an der Story. Verwenden bei "Prüfe Story #N", "Verifiziere #N" oder wenn alle Tasks einer Story gemergt sind.
argument-hint: "<Story-Nummer>"
---

# verify-story

Schicht 1 der Abnahme: **Wurde so gebaut, wie spezifiziert?** Der Skill prüft die Story in `$ARGUMENTS` gegen ihre Akzeptanzkriterien, ohne den Product Owner (PO) zu beteiligen. Ob die Spezifikation selbst richtig war, klärt `trial-feature`.

## 0. Voraussetzungen

1. Story lesen (`gh issue view <N>`) und ihre Tasks (`gh api repos/LetsFinishSchool/chronos-v3/issues/<N>/sub_issues`). Sind Tasks offen, nicht prüfen, sondern sagen, was fehlt.
2. `git pull`. Der Stand auf `main` ist der Prüfgegenstand.
3. **Läuft das Gemergte auf staging?** Letzten `deploy`-Lauf des Workflows `ci.yml` auf `main` prüfen (`gh run list --workflow ci.yml --branch main --limit 3`). Ist er rot, läuft oder älter als der letzte Merge der Story: nicht gegen staging prüfen, sondern melden und warten. Läufe ohne Änderung an Code, Seite oder Chart (nur `docs/`, `wiki/` o. ä.) überspringen `deploy` absichtlich; maßgeblich ist der letzte Lauf, in dem `deploy` lief, und ob er den letzten Code-Merge der Story enthält.
4. Testzugang: Die Anmeldung übernimmt das Skript `tools/staging-login.mjs`. `node tools/staging-login.mjs user_a` meldet den Testbenutzer über Keycloak an und gibt **nur den Pfad** einer Playwright-Zustandsdatei (`storageState`) aus. Das Passwort liest allein das Skript aus einer Datei außerhalb des Repositorys (Vorlage `tools/staging-login.example.json`, Ablageort steht im Skriptkopf). **Nie** diese Zugangsdatei lesen oder ausgeben; ein Hook blockiert das. Meldet das Skript, dass die Zugangsdatei oder Playwright fehlt, dem PO die Meldung nennen und die Prüfung gegen staging auslassen (Schritt 2 dann nur lokal).

## 1. Kriterien erfassen

Tabelle aus Akzeptanzkriterien der Story **und** den Querschnittsanforderungen der Story-DoD, die die Story berühren (Berechtigung nach M-002, Änderungsverlauf, 320 px, Übersetzung de/en, Zeitzonen, Korrelations-ID). Je Zeile: Kriterium, erwartetes Ergebnis, Rolle, Beleg-Art (Test, Lauf, Code). Unklare Kriterien nicht umdeuten: als „Spezifikation unklar“ vermerken (geht an `trial-feature`).

## 2. Belege sammeln

- **Vorhandener Test.** Ein Test, der das Kriterium prüft (Rust, Vitest, `frontend/e2e/`), ist der bevorzugte Beleg. Test benennen (Datei und Name) und, wenn nötig, einmal lokal ausführen.
- **Lauf auf staging.** Für Kriterien ohne Test: Playwright-Skript im Scratchpad (nicht im Repository, außer der PO beauftragt Aufnahme als Test), `baseURL` `https://staging.chronos-live.de`, Anmeldung nicht im Skript, sondern über `storageState` mit dem Pfad aus `tools/staging-login.mjs` (je Benutzer ein eigener Browserkontext), Rollen und Beschriftungen als Selektoren. Je Kriterium: Ergebnis, Screenshot (320, 768, 1280 px bei Oberflächen), bei Fehlern Netzwerk- und Konsolenmeldungen. Die Zustandsdatei enthält das Sitzungs-Cookie des Testbenutzers: nicht ausgeben und nicht in Berichte oder Tickets kopieren.
- **Code.** Nur für Kriterien, die sich nicht anders belegen lassen (zum Beispiel Änderungsverlauf: Test oder Abfrage im Verlauf). Als „nur im Code gelesen“ kennzeichnen, schwächster Beleg.
- Daten auf staging, die der Lauf anlegt, mit erkennbarem Präfix benennen (`qs-<Datum>-…`) und wieder entfernen, soweit die Operationen es zulassen; was bleibt, im Bericht nennen.

## 3. Bericht

Als Kommentar an der Story (kurz, Tabelle): Kriterium, Beleg (Test, Lauf, Code), Ergebnis (erfüllt, Abweichung, Lücke, Spezifikation unklar), Verweise auf Screenshots (Pfad im Scratchpad oder als Anhang im Kommentar, wenn der PO sie sehen soll). Zusammenfassung oben: x von y erfüllt.

## 4. Abweichungen behandeln

- **Abweichung von der Spezifikation** (Verhalten ≠ Kriterium) oder **Lücke ohne Beleg**: Fehlerticket mit Vorlage `bug.md`, Sub-Issue der Story, Verweis auf das Kriterium, Reproduktion, `ready-for-agent`, wenn die Task-DoR erfüllt ist. Dann mit `delegate-issue` starten. Nach dem Merge dieser Tickets den Skill erneut laufen lassen, nur für die betroffenen Kriterien.
- **Spezifikation unklar oder widersprüchlich**: kein Fehlerticket. In einer Liste an den PO sammeln und `trial-feature` übergeben.
- Ist unklar, ob Umsetzung oder Spezifikation falsch ist: dem PO vorlegen, nicht selbst entscheiden.

## Regeln

- Nichts am Code ändern, nicht mergen, keine Story schließen.
- Nur lesen und die Testbenutzer verwenden. Keine Geheimnisse ausgeben.
- Keine Prüfung gegen staging, wenn das Deployment nicht zum Merge passt.
- Wiki-Log nach `wiki/README.md` pflegen (Eintrag in `wiki/log/`).
