---
title: Wireframe-Generator und Prüfung
type: code
sources:
  - issue:#425
  - designs/wireframes/generator/S73-terminnachrichten.py
  - issue:#392
  - issue:#391
  - issue:#374
  - issue:#114
  - designs/README.md
  - docs/req42/04-product-backlog/ticket-typen.md (DoR Punkt 4)
  - designs/wireframes/generator/wirelib.py
  - designs/wireframes/generator/S103-startseite.py
  - designs/wireframes/generator/S105-basiskomponenten.py
  - issue:#119
  - designs/wireframes/generator/check.py
  - issue:#128
  - designs/wireframes/generator/S9-team-anlegen-umbenennen.py
  - issue:#167
  - designs/wireframes/generator/icons.py
  - issue:#155
  - designs/wireframes/generator/S29-anmelden.py
  - issue:#129
  - designs/wireframes/generator/S10-unter-teams-baum.py
  - designs/README.md (Abschnitt „Fehlende Komponenten“)
  - issue:#185
  - designs/wireframes/generator/S12-team-loeschen.py
  - issue:#242
  - issue:#130
  - designs/wireframes/generator/S14-termin-anlegen.py
  - issue:#229
  - issue:#265
  - issue:#269
  - designs/wireframes/generator/S239-terminliste.py
  - issue:#270
  - designs/wireframes/generator/S239-termin-detail.py
  - issue:#247
  - designs/wireframes/generator/S15-termin-aendern-absagen.py
  - issue:#356
  - issue:#288
  - designs/wireframes/generator/S143-termin-loeschen.py
  - issue:#131
  - designs/wireframes/generator/S18-antwort-setzen.py
  - issue:#134
  - designs/wireframes/generator/S30-profil.py
  - issue:#132
  - issue:#272
  - designs/wireframes/generator/S19-antwortuebersicht.py
  - issue:#327
  - designs/wireframes/generator/S312-kanaele-einrichten.py
  - issue:#409
  - designs/wireframes/generator/S35-geloeschtes-wiederherstellen.py
  - issue:#133
  - designs/wireframes/generator/S25-kanaele-einstellen.py
  - issue:#410
  - designs/wireframes/generator/S38-aenderungsverlauf.py
confidence: mittel
last-verified: 2026-12-24
---

# Wireframe-Generator und Prüfung

Wireframes nach DoR Punkt 4 entstehen per Skript in `designs/wireframes/generator/` (nur Standardbibliothek), nicht über `docs/arc42/diagramme/generator/c4lib.py`, denn das ist auf C4 zugeschnitten und liegt in `docs/`.

## Aufbau
- `wirelib.py`: Modell (Rahmen, Rechteck, Ellipse, Linie, Text, `measure_text`) erzeugt `.excalidraw` und `.svg`. Liest Farben (heller Modus), Abstände und Schriftstile aus `designs/tokens/tokens.json`, damit Füllung und Beschriftung nicht auseinanderlaufen.
- `S<Nr>-<kurzname>.py`: Modell einer Story, ist die Quelle. Nach Handarbeit im Excalidraw-Editor nicht mehr ausführen.
- `check.py`: prüft alle `designs/wireframes/*.excalidraw` (oder übergebene Dateien): JSON, eindeutige IDs, Verweise (`frameId`, `containerId`, `boundElements`, Pfeilbindungen), drei Rahmen `Mobil 320 px`, `Tablet 768 px`, `Desktop 1280 px` mit passender Breite, in jedem Rahmen die fünf Zustandsnamen (Normal, Laden, Fehler, Leer, Ohne Berechtigung) als Text, kein Hex-Wert in Texten oder Rahmennamen, jedes `{token}` existiert, SVG daneben vorhanden.

## Konventionen
- Rahmen sind Excalidraw-Elemente vom Typ `frame`, die Beschriftung steht in `name`; Kinder tragen `frameId`.
- Token-Namen stehen in Beschriftungen in geschweiften Klammern (`{bg.page}`, `{space.4}`, `{typography.style.heading-h1}`), so trennt die Prüfung sie von Fluent-Schlüsseln (`start.title`). Semantische Farben ohne Modus (`bg.page`, nicht `semantic.light.bg.page`), alles andere mit vollem Pfad.
- Ticketnummern in Beschriftungen als „Ticket 103“, nicht mit Raute: `#103` sieht für die Hex-Prüfung wie eine Farbe aus.
- Nicht zutreffende Zustände stehen als Text „Leer: nicht zutreffend …“ im Rahmen.

## Stolpersteine
- `python3 -I` nimmt das Skriptverzeichnis nicht in `sys.path` auf; die Skripte fügen es selbst ein, sonst schlägt `import wirelib` fehl.
- Textbreiten sind geschätzt (Zeichenzahl mal Faktor). Unterstreichungen und Umbrüche weichen im Editor leicht ab.
- Excalidraw kennt keine fette Schrift; der Schriftstil steht nur in der Beschriftung, die SVG zeigt ihn.
- Die Excalidraw-Datei aus #114 wurde nicht im Editor geöffnet; geprüft sind `check.py` und die SVG-Vorschau.

## Fehlende Komponenten (Regel seit 2026-12-11)
Entscheidung PO 2026-12-11: Fehlt in einem Wireframe-Task eine Komponente und bringt sie echten Mehrwert, legt der Task sie in S105 (gemeinsame Komponenten) an und verwendet sie, statt einen Design-System-Task davorzuschalten. Fehlende Tokens bleiben ein eigener Task davor. Der PR führt jede neue Komponente mit Wert und betrachteten Alternativen auf (Abschnitt „Neue Komponenten“, auch als „keine“). Die Regeln stehen in `designs/README.md`, DoR Punkt 4 und K-012 Kapitel 4 verweisen darauf (PO-Auftrag, deshalb direkt in `docs/` geändert). Die Svelte-Umsetzung ist ein Folge-Task vor den Bildschirm-Tasks (`plan-feature`).
- Vorher (S9, #128) wurde dasselbe nur als Ausnahme „auf Wunsch des Nutzers“ in S105 ergänzt.
- Offen: Ob der Merge des PR zugleich als Freigabe der neuen Komponenten gilt, ist nicht festgelegt; der PO sieht die Liste im Review.

## S103 Startseite (#114)
Variante „schlicht“ vom Product Owner gewählt (Textspalte oben links, keine Karte, keine Kopfzeile), weil sie ohne neue Komponente auskommt und #103 nicht blockiert. Ladezustand nur als Statustext. Die zunächst fehlenden Tokens hat der PO in derselben Session festgelegt und in diesem PR eintragen lassen (Abweichung von „Nicht Teil: neue Tokens“): `breakpoint.tablet` 768, `breakpoint.desktop` 1280, `size.text-max` 576 px (gestrichelte Linie). Die Rahmenbreiten von Tablet und Desktop liest das Skript aus diesen Tokens. Offen bleibt: Texte der Ladehülle stehen statisch in `index.html` (Spannung zu V-3, Hinweis an #103).

## S103 Startseite mit nächstem Termin (#272)
- PO-Rückmeldung 2026-12-22 nach der Erprobung von F-003 ersetzt die Entscheidung vom 2026-12-15: „Meine Teams“ bleibt, „Als Nächstes“ zeigt den echten nächsten Termin (Karte aus S105, F-005-Platzhalter aus S239), neben der Überschrift steht der Link „Alle Termine“ (`home-appointments-all`, Form wie „Alle Teams“), auf `/` ist kein Navigationspunkt ausgewählt. `draw_app_frame(active=None)` konnte das schon, S105 und S239 blieben byte-gleich.
- S103 lädt S239-terminliste (`NEXT`, `draw_answers`). Der Link wird im S103-Skript auf die Zeile der S105-Überschrift gesetzt (`draw_all_link`), nicht in S105.
- Zustände angemeldet: mit Termin, nächster Termin läuft (Karte gleich, Antwort dann nur lesbar nach S18), Nur Zeitpunkt (ohne Antwortbereich), ohne kommenden Termin (auch wenn alle geladenen Termine abgesagt sind), ohne Teams (Abschnitt entfällt), Laden (beide Abschnitte getrennt), Fehler je Abschnitt mit eigenem „Erneut versuchen“. „Leer“ ist jetzt gezeichnet statt nicht zutreffend.
- **Vorschlag (PO prüft im PR):** h1 „Startseite“ (`home-title`), Dokumenttitel „Startseite – Chronos“; Fluent-Schlüssel mit Bindestrich wie im Code (das Ticket nennt `home.appointments.all`).

## S105 Basiskomponenten (#119)
Ein Wireframe für alle sieben Basiskomponenten (Entscheidung PO 2026-11-27), `S105-basiskomponenten.{excalidraw,svg}`. Aufbau im Skript: `Pen` zeichnet oder misst nur (ohne Wireframe), `Specimen` ist ein Beispiel mit Beschriftung, `Section` eine Komponente je Rahmen mit Anmerkungsspalte rechts neben dem Rahmen, `flow` bricht Beispiele zeilenweise um. Maße wie Buttonhöhe 40 px (Zeile + 2 × `space.2`) werden aus Tokens abgeleitet.
- **Stolperstein:** Messen mit dem echten `pen` statt `Pen()` legt Text bei (0, 0) ab; `check.py` merkt das nicht. Messaufrufe immer mit `Pen()`.
- **Fehlende Tokens** (im Wireframe vermerkt, nicht erfunden): `bg.info-subtle`, `border.info`, `status.info` (Info-Alert nutzt `bg.brand-subtle`, `border.brand`, `text.info`; Kontrast ungeprüft), `border.warning`, ein Token für die Abdunklung hinter dem Dialog, Maßtokens für Bedienelementhöhe (40 px), Feldbreite (288 px) und Textbereich (96 px), kein Spinner. „Deaktiviert“ nutzt `bg.muted`, `text.muted`, `border.default`.
- Symbole: seit #167 Lucide statt Platzhalter, siehe [Symbolsatz](../concepts/symbolsatz.md); `Pen.icon(name, x, y, size, token)` ruft `icons.draw`, Größen aus `size.icon-*`, neuer Abschnitt „Symbole“.
- **Menüleiste** (Task 155, Story 29) ist als Komponente ergänzt: App-Icon-Platzhalter, Name, Menü-Button (Mobil Icon-Button), Menü; Exemplare geschlossen/geöffnet. Details beim Abschnitt S29.
- Schatten (`shadow.sm`, `shadow.lg`) stehen nur in der Anmerkung, die Zeichnung kennt keine Schatten.
- Wie bei S103 nicht im Excalidraw-Editor geöffnet; geprüft über `check.py` und die mit `rsvg-convert` gerenderte SVG.

## S9 Team anlegen und umbenennen (#128)
`S9-team-anlegen-umbenennen.py` lädt `S105-basiskomponenten.py` per `importlib` (Dateiname mit Bindestrich, kein `import`) und nutzt dessen Zeichner (`draw_button`, `draw_alert`, `draw_list("laden")`, `draw_control_box`, `draw_message`, `draw_overlay`); Listenzeile, Seitenkopf und Feld mit Wert sind eigene Zeichner im Skript. Pro Rahmen elf Bildschirme (Teamliste: Normal, Normal mit Statusmeldung, Leer, Laden, Fehler; Dialoge Anlegen und Umbenennen: Normal, Feldfehler, Laden, Speichern fehlgeschlagen); die Höhe ergibt sich aus einem Messlauf mit `Pen()`. „Ohne Berechtigung“ ist nicht zutreffend (M-002: alle Mitglieder gleichberechtigt, nur eigene Teams in der Liste).
- **Auf Wunsch des Nutzers in S105 ergänzt** (obwohl das Ticket neue Komponenten ausschloss): Button mit Icon, Icon-Button (quadratisch 40 px, Text als aria-label), Bottom Sheet (nur Mobil, ab Tablet Dialog), `draw_overlay` für beide, Platzhalter-Symbole (plus, check, close, pencil, refresh) aus Linien (seit #167 Lucide: plus, check, x, pencil, refresh-cw). Buttonbreite rechnet die Schriftmessung mit `LABEL_RENDER_FACTOR` 1.15 im Baustein selbst, weil die geschätzte Textbreite sonst Labels über den Rand laufen lässt.
- **Entscheidungen** (vom PO zu prüfen): „Team anlegen“ im Kopf in allen Zuständen (im Laden deaktiviert; Mobil nur Plus); „Umbenennen“ nur als Stift; während Speichern sind Abbrechen, Feld und Schließen-Knopf deaktiviert, der Haupt-Button zeigt „Lädt …“ ohne Symbol; Abbrechen ohne Symbol; Dialog auf Mobil als Bottom Sheet.
- **Weiter fehlend im Design-System:** Listenzeile mit Aktion, Seitenkopf mit Hauptaktion, Leerzustand mit Aktion, Dialog mit Formularfeld (der Symbolsatz kam mit #167).
- Lange Eingabewerte im Feld werden mit „…“ gekürzt gezeichnet (`fit_one_line`), sonst läuft der Text in die Fehlermeldung.
- Wie bei S103/S105 nicht im Excalidraw-Editor geöffnet; geprüft über `check.py` und die mit `rsvg-convert` gerenderte SVG.

## S29 Anmelden und Abmelden (#155)
`S29-anmelden.{excalidraw,svg}`, sieben Zustände je Rahmen: abgemeldet, angemeldet, Menü geöffnet, Weiterleitung (Laden), `/?login=failed` (Fehler), `/?login=denied` (Ohne Berechtigung), Sitzung beendet; „Leer“ nicht zutreffend. Das Skript lädt Button und Alert aus `S105-basiskomponenten.py` per `importlib` (Dateiname mit Bindestrich, nicht importierbar) und nutzt deren `Pen`, `draw_button`, `draw_alert`.
- **Menüleiste ist Komponente in S105** (Wunsch des Nutzers 2026-12-06, vorher Platzhalter in S29): `draw_app_bar(width, side, menu_open, items)` und Abschnitt „Menüleiste“ (geschlossen/geöffnet, je Rahmen) in `S105-basiskomponenten.py`; S29 ruft sie nur auf. Es fehlen weiter Info-/Warnungs-Tokens (Ersatz wie in S105), Menübreite 160 px hat kein Token.
- **Menüleiste im Detail:** Unter `breakpoint.tablet` ist der Menü-Button ein Icon-Button aus S105 mit `circle-user` (Name „Konto“ als aria-label), ab Tablet bleibt der Text „Konto“. Links vom Namen „Chronos“ steht ein gestrichelter 24-px-Platzhalter als App-Icon: Der Symbolsatz hat kein App-Symbol, neue Symbole gibt es nur über ein Design-System-Ticket, das Logo ist offen.
- **Zeilenhöhe:** Die Anmerkungen neben einem Zustand sind länger als 400 px; das Skript misst sie in einem Probelauf (`row_heights`) und vergrößert die Zeile, sonst überlappen sie.
- Entscheidung PO 2026-12-04: minimale Oberfläche, die Anmeldemaske liefert Keycloak. Warnung-Alert für „abgelehnt“, Info-Alert für „Sitzung beendet“, Fehler-Alert für „fehlgeschlagen“ ist meine Wahl (im PR zu prüfen). Adresse der Ansicht „Sitzung beendet“ ist offen (Umsetzung).
- **Stolperstein Abhängigkeit:** Weil S29 die Zeichner aus S105 lädt, ändert jede Änderung an S105 (zuletzt Lucide-Symbole aus #167, Buttonbreite mit `LABEL_RENDER_FACTOR`) die Ausgabe von S29. Nach einem Rebase auf `main` das Skript neu laufen lassen und `git diff designs/wireframes` prüfen; `check.py` merkt veraltete Ausgabe nicht.

## S10 Unter-Teams und Team-Baum (#129)
`S10-unter-teams-baum.{excalidraw,svg}`, elf Bildschirme je Rahmen: Baum (Normal mit acht Ebenen, Normal mit eingeklappten Teams, Normal mit Statusmeldung, Leer, Laden, Fehler) und Dialog „Unter-Team anlegen“ (Normal, Feldfehler, Laden, Speichern fehlgeschlagen, Ohne Berechtigung). Das Skript lädt S105 und S9 per `importlib` (Hilfsfunktion `load`) und nutzt von S9 Seitenkopf, Leer-/Lade-/Fehlerseite, `dialog_screen`, `actions`; der Layoutteil (Rahmen, Zeilenhöhen) ist aus S9 kopiert, weil S9 `SCREENS` als Modulkonstante nutzt.
- **Layout (Wunsch des PO nach dem ersten PR-Stand):** Der Inhalt hat feste Höchstbreite `size.text-max` und steht auf Tablet und Desktop **mittig** (`centered_screen`); S9 stellt die Liste weiter linksbündig dar, die beiden Wireframes widersprechen sich hier, bis S9 nachgezogen wird.
- **Baumzeile** (eigener Zeichner `draw_row`): Einrückung `space.6` je Ebene (= Breite des Ein-/Ausklapp-Knopfs, `size.icon-lg`), Mobil höchstens 2, ab Tablet höchstens 6 Ebenen. Die Beziehung zeigen dünne senkrechte Führungslinien (`border.default`) mittig unter dem Knopf jedes Oberteams durch alle seine Unter-Teams; die Trenner zwischen Zeilen beginnen an der Ebene der Zeile, so kreuzen sie keine Führungslinie. Tiefer: Pfadzeile der Oberteams, vorn mit „… › “, einzelner Name am Ende mit „…“ gekürzt (Vorschlag, PO prüft im PR). Mobil stehen die Aktionen unter dem Namen, ab Tablet rechts daneben. Ganz rechts bleibt ein gestrichelter Platz in Buttongröße für „Löschen“ (S12).
- **Ein-/Ausklappen:** Knopf 24 × 24 px (Mindestzielgröße) vor dem Namen, Winkel nach unten/rechts, nur bei Teams mit Unter-Teams (sonst Platz frei), auch bei „Nicht Mitglied“-Zeilen (nur Ansicht). Eingeklappt steht unter dem Namen die Anzahl aller Unter-Teams. Vorschläge: Standard aufgeklappt, Zustand nicht gespeichert, „Unter-Team anlegen“ klappt das Oberteam auf. Die Story #10 hat dafür kein Akzeptanzkriterium.
- **Statusmeldung** nennt Team und Oberteam („Unter-Team „Lagerleitung“ von „Jugendkreis“ angelegt.“), der Baum zeigt die neue Zeile.
- **Nicht Mitglied** ist ein Badge neutral aus S105 (Text, keine reine Farbe) ohne Aktionen. Fachlich: die Person ist in „Küchenteam“ (Ebene 7) Mitglied, die Oberteams durch Vererbung nach oben, die Unter-Teams erben nicht nach unten; Geschwister der Oberteams und Unter-Teams ohne eigene Mitgliedschaft erscheinen gekennzeichnet.
- **Ohne Berechtigung** nur im Dialog (Team weg oder Mitgliedschaft weg, gleiche Meldung, Warnung-Alert, nur „Schließen“); im Baum selbst nicht zutreffend, ebenso Zyklusfehler (Teams werden in F-001 nicht verschoben).
- **Als fehlend gemeldet** (im Wireframe vermerkt, Kommentar im Ticket): Baumzeile als Komponente, Symbole für „Unter-Team anlegen“ und „Löschen“ (hier `plus`) und fürs Ein-/Ausklappen (Winkel aus S105-Auswahlfeld per `Pen.chevron`, rechts gespiegelt nachgebaut), Baum-Semantik (`aria-level`), `border.warning`.
- Stolperstein: `check.py` meldet jedes `{name}` in einer Beschriftung als Token; ein fehlendes Token darum ohne Klammern schreiben.
- Wie bei S9 nicht im Excalidraw-Editor geöffnet; geprüft über `check.py`, zweiten Lauf ohne Diff und die mit `rsvg-convert` gerenderte SVG.

## S12 Team löschen (#185)
`S12-team-loeschen.{excalidraw,svg}`, vierzehn Bildschirme je Rahmen (seit #335; zuvor elf): Baum (Normal mit Aktion „Löschen“, Normal nach Löschen mit Statusmeldung „Team gelöscht“, Leer nach Löschen des letzten Teams) und Bestätigungsdialog (Normal ohne Unter-Teams, Normal mit Unter-Teams, seit #335 drei Normal-Varianten mit Terminen, Variante mit Hinweis zur Wiederherstellbarkeit, Laden: Zählung lädt und Löschen läuft, Fehler: Zählung nicht ladbar und Löschen fehlgeschlagen, Ohne Berechtigung). „Leer“ im Dialog nicht zutreffend. Das Skript lädt S10 per `importlib` und nutzt dessen `s9`/`s105`-Instanzen.
- **Löschen-Aktion in der Baumzeile:** S10 zeichnet die Zeile über Modulvariablen. S12 setzt `s10.ACTIONS`, `s10.RESERVED_ACTIONS = 0` und ersetzt `s10.draw_actions`, damit die dritte Aktion den in S10 freigehaltenen Platz einnimmt. Ändert sich S10 (Namen dieser Variablen), muss S12 nachgezogen werden.
- **Neue Komponente in S105:** „Bottom Sheet mit gestapelten Aktionen“ (`draw_overlay(..., stacked=True)`, Button mit fester Breite über `variant["width"]`, Text bricht um). Grund: Der Gefahr-Button nennt die Zählung („Team und 3 Unter-Teams löschen“, 325 px) und passt auf Mobil nicht neben „Abbrechen“ in das Sheet (272 px). Haupt-Aktion oben. Ohne `stacked` bleibt die Ausgabe von S9, S10, S29 und S103 byte-gleich.
- **„Ausdrücklich“ (Vorschlag, PO prüft):** eigener Dialog, Gefahr-Button benannt nach dem Ergebnis, Fokus beim Öffnen auf „Abbrechen“, kein Tippen des Namens, keine Checkbox. Der Gefahr-Button bleibt ohne Zählung deaktiviert (Fehler bei der Zählung). Zählung enthält alle Unter-Teams, auch solche ohne eigene Mitgliedschaft der Person (PO prüft).
- **Termine (#335):** Die Zeile „Termine“ (`count_row`, wie „Unter-Teams“) ersetzt den Platzhalter; bei 0 entfällt sie (Vorschlag, wie „Unter-Teams: 0“ nie vorkommt). Dialogvarianten: ohne Termine, ein Termin, mehrere, Unter-Teams und Termine (vierzehn Bildschirme je Rahmen). Gefahr-Button „Team und 1 Termin löschen“ / „Team und 5 Termine löschen“ / „Team, 3 Unter-Teams und 5 Termine löschen“ (Vorschlag, PO bestätigt im PR). Zähl- und Fehlertext nennen Termine. Stolperstein: der längste Button (432 px) passt ab Tablet nicht neben „Abbrechen“ (528 px innen); `delete_dialog` stapelt dann auch im Dialog (`needed > inner`). Hinweis „30 Tage wiederherstellbar“ bleibt Variante, bis #35 da ist. Keine neue Komponente. Fluent: `team.delete.text` und `team.delete.submit` je eine Nachricht mit Auswahl für Ein-/Mehrzahl, Parameter `$children`, `$appointments`.
- **Symbol „Löschen“:** Der Symbolsatz hatte keins; erst Platzhalter `x`, dann auf Wunsch des PO (2026-12-12) Lucide `trash-2` (Papierkorb) in `icons.py` und im S105-Abschnitt „Symbole“ ergänzt (Geometrie aus lucide-static 1.87.0, aus Feather, MIT). K-012 Abschnitt 5 führt es seit #236. Gefahr-Button im Dialog ohne Symbol.
- Wie bei S9/S10 nicht im Excalidraw-Editor geöffnet; geprüft über `check.py`, zweiten Lauf ohne Diff und die mit `rsvg-convert` gerenderte SVG.

## S14 Termin anlegen (#130)
`S14-termin-anlegen.{excalidraw,svg}`, dreizehn Bildschirme je Rahmen: Terminliste als Kontext (Einstieg, nach dem Anlegen mit Statusmeldung; die Liste selbst zeichnet S239, hier ein gestrichelter Platzhalter), Dialog Normal (Treffen frisch geöffnet, Team-Auswahl geöffnet, Frist oder Marke ausgefüllt), Fehler (Pflichtfelder, Länge und Reihenfolge, Anlegen fehlgeschlagen, Teams nicht ladbar), Laden (Teams laden, Anlegen läuft), Leer (kein Team, Weg „Zu den Teams“), Ohne Berechtigung (Team nicht mehr erlaubt, Warnung-Alert). Das Skript lädt S10 per `importlib` und nutzt dessen `s9`/`s105` und `centered_screen`; Formularzeichner (`field`, `date_time`, `kind_group`, `draw_form`) sind eigen.
- **Keine neue Komponente.** Die Dialoge nutzen `draw_overlay` aus S105 (Mobil Bottom Sheet mit gestapelten Aktionen, ab Tablet Dialog; Muster S15/S143, Gefahr-Button, Fokus beim Öffnen auf „Abbrechen"), Dialoginhalt sind Absätze. Datum und Uhrzeit sind Textfelder mit nativem Eingabetyp (zwei nebeneinander, eine Fehlermeldung für die Gruppe), Art ist eine Radiogruppe mit Beschreibung je Option statt der Kacheln des Entwurfs „Ausblick Termine“, die Team-Auswahl ein Auswahlfeld. Als fehlend gemeldet: Kalender- und Uhrsymbol, Zeichenzähler; Verhalten „Sheet höchstens Fensterhöhe, Inhalt scrollt, Titel und Aktionen stehen fest“ ohne eigenes Bild.
- **Eigene Entscheidungen (PO prüft):** Beginn und Ende haben je Datum und Uhrzeit (der Entwurf hat ein gemeinsames Datum; Termine über Mitternacht sonst unmöglich); bei Frist heißt die Gruppe „Zeitpunkt“, das Ende entfällt, sein Wert bleibt beim Wechsel der Art gespeichert; Team bei genau einem Team vorgewählt; Unter-Teams im Auswahlfeld mit Pfad „Oberteam › Unter-Team“; Ohne Berechtigung nur beim Absenden (Mitgliedschaft nach dem Öffnen verloren), Teamliste lädt neu; Ohne Team ersetzt Text mit „Zu den Teams“ das Formular.
- **Annahmen der Planung** (im PR zu bestätigen): Titel Pflicht, höchstens 100 Zeichen; Ort optional, höchstens 100; Beschreibung optional, höchstens 2000; Beginn in der Vergangenheit erlaubt. Zeitzone: nur der Hinweis „Alle Zeiten gelten in Europe/Berlin.“, Auswahl kommt mit Ticket 16.
- Stolpersteine: Statusmeldung nennt den Titel als Beispieltext („Termin „Leitungsrunde“ angelegt.“), ohne `{…}`, weil `check.py` jede Klammer als Token liest; „Task 242“ statt „#242“ (Hex-Prüfung). Wie bei S9/S10/S12 nicht im Excalidraw-Editor geöffnet; geprüft über `check.py`, zweiten Lauf ohne Diff und die mit `rsvg-convert` gerenderte SVG.

## Angleichung an Lagerfeuer (#229)
S105, S29, S103 und S9 folgen der gewählten Richtung A (`designs/entwurf/richtung-a/`); Tokens aus #221.
- **Maße in S105:** `CONTROL` = `size.control` (44 px) für Button, Icon-Button, Felder und Schließen-Knöpfe; Buttons sind Pillen (Ecken = halbe Höhe) in der Schrift `nav` (Nunito), Felder `radius.lg` auf `bg.surface`, Karten/Listen `radius.xl`, Dialog/Sheet/Leerzustand `radius.2xl`. Die Änderung wirkt auf S10, S12, S14 (laden S105 bzw. S9), sie müssen nach jeder S105-Änderung neu erzeugt werden.
- **Neue S105-Komponenten:** Logo mit Staging-Band (Bildmarke als Platzhalter aus Linien), App-Rahmen (`draw_app_frame(width, height, auth, active, menu_open, staging)` gibt Zeichner und Inhaltsfläche zurück; Leiste unten unter 768 px, Rail ab 768, Seitenleiste ab 1280; abgemeldet nur Kopfzeile), Konto-Menü (nur „Abmelden“), Team-Kachel mit `draw_avatar`, Karte „Als Nächstes“. Die Menüleiste aus #155 (`draw_app_bar`) ist entfallen. Navigation zeigt nur Termine, Teams, Konto (kein „Mehr“, K-012 Abschnitt 5).
- **Story-Wireframes:** zeichnen den Rahmen über `S105.draw_app_frame`, der Inhalt steht mittig in `size.content-max` (`Inhaltsfläche`). S103 zeigt die Startseite für Angemeldete (Termine: „Als Nächstes“, „Meine Teams“), S29 die Anmeldezustände mit Display-Überschrift und `arrow-right` im Button, S9 Teamliste mit Initiale (Zeilenhöhe 68 px).
- **Symbole:** `icons.py` um calendar, users, log-out, chevron-right, chevron-down, arrow-right ergänzt (Geometrie aus `@lucide/svelte` 1.89, `rect` von calendar als Pfad). `log-in`, `settings` fehlen weiter in K-012 und werden nicht gezeichnet.
- **Stolpersteine:** Der Rahmen braucht die Bildschirmhöhe vorab; die Skripte messen den Inhalt mit `Pen()` und rechnen Leiste/Rand dazu. Konto-Menü-Breite 240 px, Kachelhöhe 72 px und Pille 56 × 30 px haben kein Token.

## S239 Termine ansehen (#242)
`S239-termine-ansehen.{excalidraw,svg}`, Story #239. Terminliste: Normal kommend, Normal Vergangene (mit Hinweis „gekürzt“ bei mehr als 200 Einträgen, Annahme aus #243), Leer als Mitglied (mit „Termin anlegen“), Leer bei Vergangene (ohne Button), Leer ohne Team (Weg „Zu den Teams“, ohne Kopf-Button und Umschalter), Laden, Fehler. Termin-Detail: Normal als Treffen, abgesagt, Frist/Marke, Laden, Fehler, „nicht gefunden“ (zugleich „Ohne Berechtigung“, gleiche Meldung für unbekannt, fremd, gelöschtes Team). Nicht zutreffend: Liste ohne Berechtigung, Detail leer. Das Skript lädt S105 und S9 per `importlib`; der Layoutteil (Rahmen, Zeilenhöhen) ist wie bei S10 kopiert.
- **Neue Komponente in S105: Umschalter** (`draw_toggle_group(selected, state, width=None)`, Abschnitt „Umschalter“): zwei gleich breite Segmente, gewähltes mit Symbol `check` und Text (nicht nur Farbe), `role=radiogroup`. Ohne `width` ca. 158 px je Segment; auf Mobil (Spalte 288 px) läuft das über, deshalb `width`: volle Spaltenbreite, Segmente teilen sie auf. Ausgabe von S9, S10, S12, S29, S103 blieb byte-gleich.
- **Zeit und Datum (Entscheidung, PO prüft im PR):** Tagesgruppen mit Überschrift (Wochentag, Tag, Monat, Jahr nur wenn nicht laufend); Zeile nur mit Uhrzeit; Treffen als Bereich „19:00 – 21:00 Uhr“, mehrtägig mit Wochentag und Datum am Ende; Frist/Marke nur „23:59 Uhr“ (kein „bis“/„ab“, die Art unterscheidet beides nicht); Detail mit vollem Datum je Angabe und Zeitzone als eigene Zeile bis #16. Vergangene: jüngster zuerst, auch innerhalb eines Tages.
- **Terminzeile** (Zeit, Titel, Abzeichen Art/„Abgesagt“, Team · Ort, Winkel) und Beschriftung/Wert-Liste sind im Story-Wireframe gezeichnet, keine Komponenten (erst bei Wiederkehr nach S105 heben, etwa Startseite #227). Aufbau auf allen Breiten gleich, weil mehrtägige Zeiten keine feste Zeitspalte tragen. Der Symbolsatz kennt `clock`, `map-pin`, `flag`, `ban` nicht; die Angaben tragen Text.
- Stolpersteine: `#<Zahl>` in Beschriftungen trifft die Hex-Prüfung (daher „Ticket 239“); Zwischenstände mit unvollständigen Zuständen sind für `check.py` rot, deshalb ein Commit für Skript und Ausgabe; Messen nur mit `Pen()`.
- Offen: PO-Prüfung im PR (Umschalter als neue Komponente, Zeitdarstellung, „Vergangene“ statt „Kommend und Vergangene“ als Ansicht). Wie bei S9–S12 nicht im Excalidraw-Editor geöffnet; geprüft über `check.py`, zweiten Lauf ohne Diff und die mit `rsvg-convert` gerenderte SVG.

## S10, S12, S14 und S239 im App-Rahmen (#265)
- Alle fünf Story-Wireframes (S9, S10, S12, S14, S239) zeigen Seiten und Dialoge im App-Rahmen. In S9 tragen `framed_screen`, `framed_dialog` und `framed_dialog_screen` den Parameter `active` (Standard `"teams"`, S14 und S239 `"termine"`); `framed_dialog_screen(..., active=...)` nimmt ihn nur als Schlüsselwort.
- Die erste Anmerkung je Rahmen kommt aus `s9.frame_line(bp, dialog, active)`. Wer einen Wireframe auf den Rahmen umstellt, ruft sie, statt den Satz zu kopieren; „Rand oben“ ist bei Dialogen `bp["top"]`, sonst `FRAME_TOP`.
- Eigene Dialogzeichner (`denied_dialog` in S10, `delete_dialog` in S12, `dialog_screen` in S14) bleiben unverändert und werden außen mit `s9.framed_dialog(...)` umhüllt. `size.text-max` steht nur noch für die Dialogbreite, nicht mehr für die Seitenbreite.
- Geprüft: `check.py` grün, zweiter Lauf ohne Diff, SVGs mit `rsvg-convert` bei 320, 768 und 1280 px angesehen. Keine neuen Komponenten und Tokens.

## Nachbesserung auf Wunsch des PO (#265, 2026-12-15)
- **Aktiver Navigationspunkt** in S105 wie im Code (`AppNav.svelte`): in der Seitenleiste eine Pille um die ganze Zeile (Fläche `bg.brand-subtle`, Rahmen `border.nav-active` 2 px), Beschriftung `text.primary` (extrabold, im Wireframe nicht darstellbar), Symbol `text.brand`; in Leiste und Rail die Beschriftung ebenfalls `text.primary`. Der frühere Balken links entfällt. Regel: bei Abweichung zwischen Wireframe und Code gilt der Code, wenn der PO ihn so abgenommen hat.
- **Umschalter** (S105) neu gezeichnet: Pillen nebeneinander statt Segmentleiste mit Haken, Auswahl wie die Navigation, keine Vollbreite mehr; Beschriftung „Kommende“/„Vergangene“. Signatur `draw_toggle_group(selected, state)` (Parameter `width` entfallen).
- **S239** folgt dem Entwurf (`designs/entwurf/richtung-a`, Ausblick Termine): Wochengruppen (Diese/Nächste Woche, Monat; Vergangene: Letzte/Vorletzte Woche) statt Tagesgruppen, Datumskachel 52 px (Detail 68 px) ohne Token, Zeile ohne Winkel, Abzeichen nur für Frist/Marke und Abgesagt, Detail mit Rücklink, großer Kachel, Art und Team über dem Titel. Damals fehlten Symbole für Zeit, Ort, Frist, Absage (Trennpunkt als Ersatz); überholt durch #269: `clock`, `map-pin`, `ban`, `chevron-left` freigegeben, `flag` entfällt (Frist/Marke unsichtbar), Tokens der Datumskachel als Vorschlag (siehe Abschnitt zu #269).

## S239-terminliste, Liste vom Detail getrennt (#269)
- Der PO fand S239 nach #265 noch zu weit vom Entwurf; Liste und Detail sind getrennte Wireframes. `S239-terminliste.{excalidraw,svg}` zeigt die Liste, `S239-termine-ansehen` nur noch das Detail (bis #270 es überarbeitet und umbenennt). Das Detail-Skript lud damals `appt`, Zeitzone, `error_block`, `centered_screen` (seit #270 stattdessen `draw_back`, `draw_title`, ohne Zeitzone) und das Rahmenlayout (`draw_breakpoint(wf, bp, x, y, screens, not_applicable)`, `write_wireframe`) aus dem Listen-Skript.
- **PO-Entscheidungen vor der Umsetzung (2026-12-15):** Liste auf der Startseite `/` ohne „Meine Teams“ (**ersetzt am 2026-12-22, siehe Abschnitt S103 Startseite (#272)**; die Anmerkungen in `S239-terminliste.py` nennen noch den alten Stand, weil S239 nicht Teil von #272 war); „Als Nächstes“ mit dem nächsten nicht abgesagten Termin, ohne Dopplung in der Liste; Link „Vergangene >“ neben „Demnächst“ statt Umschalter; Vergangene als Unterseite mit Rücklink, Wochen- dann Monatsgruppen; Absage wie Entwurf (durchgestrichen, neutrales Badge „Termin abgesagt“ mit `ban`; Rot bleibt der eigenen Antwort aus F-005); Frist/Marke im UI unsichtbar, Zeitpunkt „23:59 Uhr“, Zeiten mit „Uhr“; Antworten (F-005) als gestrichelte Platzhalter in Karte und Zeile; Laden als Skelett. Designziele des PO: nächster Termin sofort, Wochenüberblick, Wer/Wann/Wo, Antworten nah.
- **Neue S105-Komponenten:** Datumskachel (`draw_date_tile`, 52/68 px ohne Token, aus dem S239-Skript verschoben, geometriegleich), Badge mit optionalem Symbol (`variant["icon"]`, `BADGE_CANCELLED`), „Als Nächstes“-Karte Zustand `termin` (`draw_next_card(width, "termin", appointment, footer)`; `footer` zeichnet einen Bereich der Seite, hier F-005). Helfer `draw_time_place` (clock/map-pin, Ort bricht um, wenn beides nicht in eine Zeile passt). Umschalter aus #242/#265 wird nicht mehr genutzt, bleibt in S105.
- Fluent-Schlüssel im neuen Wireframe mit Bindestrich wie im Code (`appointments-title`), nicht mit Punkt wie im alten S239.
- **Stolpersteine:** Mobil bricht die Überschrift „… Zustand Ohne Berechtigung …“ um, `check.py` findet den Zustandsnamen dann nicht mehr; ihn im n/a-Kasten nennen. Unverändertheit von Bildschirmen über Byte-Vergleich (andere Wireframes) bzw. gerenderten Pixelvergleich je Rahmen (Detail nach Verschiebung, Abweichung ≤ 2 Pixel Kantenglättung). Durchstreichen ist eine Linie je umbrochener Titelzeile; die geschätzte Textbreite lässt sie leicht überstehen.
- Beide Vorschläge (Datumskachel-Tokens, Art Frist/Marke nicht sichtbar) sind angenommen und in K-012 und das Glossar eingearbeitet.

## S239-termin-detail, Detail nach Entwurf (#270)
`S239-termin-detail.{excalidraw,svg}` (per `git mv` aus `S239-termine-ansehen.*`). Zustände: Normal als Treffen, mehrtägig, abgesagt, Frist/Marke, Laden (Skelett), Fehler, Nicht gefunden (= Ohne Berechtigung); Leer nicht zutreffend.
- **PO-Entscheidungen vor der Umsetzung (2026-12-17):** Zeitzone nicht anzeigen, Zeiten in der Zeitzone der Person (K-007; bis #16 Europe/Berlin wie Story 239); Angaben kompakt mit Symbolen (`calendar`, `clock`, `map-pin` in `text.brand`, `size.icon-md`) statt Beschriftung/Wert-Liste, für Hilfstechnik `dl` mit unsichtbaren Beschriftungen; „Bearbeiten“ oben rechts neben dem Rücklink (Mobil nur Stift), daneben Icon-Button „…“ (`ellipsis`) mit Menü für Absagen (Story 15) und Löschen (#143); unten Platz für Rückmeldungen (Deine Antwort #18, Nachrichten #73, Antwortübersicht #19), Desktop zwei Spalten 3 : 2 wie im Entwurf. Aktionen und Rückmeldungen sind gestrichelte Platzhalter.
- **Eigene Entscheidungen (PO prüft im PR):** Titel auf Mobil `heading-h2` (neben der 68-px-Kachel bleiben ca. 200 px, „Anmeldeschluss“ passt in h1 nicht), sonst h1; über dem Titel nur das Team (Art unsichtbar seit #269); Rücklink „Termine“ wie in der Liste; mehrtägig „Freitag, 18. – Sonntag, 20. Dezember“ und „Fr 18:00 – So 14:00 Uhr“; bei Frist/Marke kein Rückmeldeplatz, Karte bleibt auf Desktop in der linken Spalte; Aktionsplätze nicht in Laden/Fehler/Nicht gefunden.
- **Technik:** `s9.framed_screen(..., max_width=)` erlaubt eine breitere Spalte (hier `WIDE_MAX` 1040 px ohne Token, Vorschlag `size.wide-max`); `tl.draw_title(..., text_style=)` streicht auch große Titel durch. S9 blieb byte-gleich, die Liste bis auf die Leinwand-Anmerkung mit dem neuen Namen. Symbol `ellipsis` neu in `icons.py` und im S105-Abschnitt „Symbole“; K-012 führt es nur als „Navigation Mehr“, die neuen Verwendungen stehen im Vorschlag `wiki/proposals/2026-12-17-symbole-termin-detail.md`.
- Geprüft: `check.py` grün, zweiter Lauf ohne Diff, SVG mit `rsvg-convert` und `magick -crop` je Rahmen angesehen. Keine neue Komponente; Karte „Wann und wo“ im Story-Wireframe gezeichnet, weil sie bisher nur hier vorkommt (Wiederkehr bei Veranstaltungen F-004 ohne Entwurf offen). `s9.frame_line(..., column=)` nennt die Spaltenbreite je Zustand (Schlüssel `column` im Zustand), das Skelett steht auf Desktop in der linken Spalte.

## S15 Termin ändern, verschieben und absagen (#247)
`S15-termin-aendern-absagen.{excalidraw,svg}`, einundzwanzig Bildschirme je Rahmen: Detail mit Aktionen (Normal, Menü „…“ geöffnet, nach dem Speichern), Dialog Bearbeiten (Mit Ende, verschoben, Nur Zeitpunkt, Eingaben ungültig, Laden: Termin wird geladen / Speichern läuft, Fehler: Speichern fehlgeschlagen / inzwischen abgesagt, Ohne Berechtigung: nicht mehr verfügbar), Dialog Absagen (Normal, Laden, Fehler, nicht mehr verfügbar), abgesagter Termin in Detail (Aufruf, nach dem Absagen, Menü mit deaktiviertem „Absagen“ und Löschen-Platzhalter) und Liste, Detail „nicht gefunden“. „Leer“ nicht zutreffend, Laden/Fehler der Seite selbst stehen in S239.
- Das Skript lädt S14 (Formularfelder `field`, `date_time`), S239-termin-detail (Kopf, Karte, `body_part`, `page_not_found`) und über dessen `tl` die Terminliste samt `write_wireframe`; die Dialoge zeichnet `dialog(...)` wie S14, mit `stacked` (nur Mobil) wie S12.
- **Entscheidungen (PO prüft im PR):** Verschieben = Beginn/Ende ändern, kein eigener Dialog; Art und Team als deaktivierte Felder mit Hinweis; „Absagen“ als Menüeintrag mit Erklärung neben gestricheltem „Löschen“ (Ticket 143); Absagen-Dialog mit Gefahr-Button „Termin absagen“ und „Nicht absagen“ (Fokus darauf), Satz zur Abgrenzung von Löschen; abgesagter Termin: kein „Bearbeiten“, Alert mit Hinweis „wird nicht geändert“; Fehlerfall „inzwischen abgesagt“ als Vorschlag `state_conflict` für Task 248.
- **Keine neue Komponente.** Das Menü (`draw_menu`, Erklärung bricht auf Mobil um, Zeilenhöhe wird je Eintrag gemessen) ist im Story-Wireframe gezeichnet, Breite 280 px ohne Token.
- Stolperstein: Zeilennummern in den Anmerkungen („Zeile 13“) sind von Hand gepflegt; nach Umordnen von `SCREENS` prüfen.
- Geprüft: `check.py` grün, zweiter Lauf ohne Diff, SVG mit `rsvg-convert` je Rahmen angesehen (Mobil).

## S15 ergänzt: Absage zurücknehmen (#356)
- S15 hat neun Bildschirme mehr (jetzt dreißig je Rahmen, Zeilen 22–29 neu, Zeile 21 geändert): Menü des abgesagten Termins mit „Absage zurücknehmen“ an der Stelle von „Absagen“ (nie beide zugleich), Dialog (Normal, Laden, Serverfehler, nicht mehr verfügbar, inzwischen schon geplant als Info-Alert), danach Detail mit Statusmeldung, Menü des geplanten Termins (Bearbeiten/Absagen/Löschen) und Liste ohne Abzeichen. Hinweis-Alert beim abgesagten Termin lautet in S15 jetzt „Du kannst die Absage zurücknehmen“.
- **Stolperstein:** S143 lädt S15 und liest `MENU_ITEMS`, `CANCELLED_MENU_ITEMS`, `CANCELLED_NOTICE`. Diese Werte nicht ändern, sondern neue danebenstellen (`REINSTATE_*`, `PLANNED_MENU_ITEMS`); `detail_factory(cancelled_notice=)` akzeptiert zusätzlich einen Text. Prüfen: `sha256sum` aller übrigen Wireframes vor/nach dem Lauf.
- **Vorschlag (PO entscheidet im PR):** Bestätigungsdialog (empfohlen, weil Dritte benachrichtigt werden) oder Sofortaktion; Primär-Button statt Gefahr. Symbol `refresh-cw` als Ersatz, passender wäre `rotate-ccw`/`undo-2` (Design-System-Ticket nötig, K-012).
- Keine neue Komponente, keine Tokens. Geprüft: `check.py`, zweiter Lauf ohne Diff, SVG per `rsvg-convert`.

## Art „Mit Ende“ / „Nur Zeitpunkt“ in S14 und S15 (#278)
PO 2026-12-17: Die Radiogruppe „Art“ heißt „Mit Ende“ (Beginn und Ende, Rückmeldung) und „Nur Zeitpunkt“ (ohne Ende, ohne Rückmeldung), beide mit Beschreibungstext. Fluent-Schlüssel `appointment.kind.ranged` / `appointment.kind.point`. Die Wörter Frist und Marke stehen in S14/S15 nirgends mehr (auch nicht in Anmerkungen); intern bleibt `kind` im Datenmodell. Die Konstanten `MEETING`/`DEADLINE` in den Skripten blieben unverändert. S239-Skripte sind nicht Teil dieses Tasks und nennen Frist/Marke noch in Anmerkungen. Festgehalten im Glossar (`docs/req42/08-terminologie/glossar.md`). Kleine Textänderung verschiebt die laufenden Element-IDs, daher große Diffs der `.excalidraw`/`.svg`; zweiter Lauf ist stabil.

## S16 Zeiten in der Zeitzone der Person (#284)
- `S16-zeitzone-anzeige.py` lädt S239-terminliste, S239-termin-detail und S14 und zeichnet Terminliste, Detail und Dialog „Termin anlegen“ als Ausschnitte in je vier Zuständen: Zone gleich, weicht ab, Tagwechsel, Gerätezone unbekannt. Beispiel: Gerät `Europe/London`, Termin `Europe/Berlin`.
- **Vorschlag (PO bestätigt im PR):** Zeit der Person vorn, bei Abweichung Zusatzzeile „19:00 – 21:00 Uhr (Europe/Berlin)“ (Schlüssel `appointment-time-in-zone`); Datum in der Zusatzzeile nur bei Tagwechsel; Kachel und Wochengruppe folgen der Zone der Person. Unbekannte Gerätezone: Alert Info oben, jede Zeit mit Zone des Termins in Klammern. Dialog: Eingabe bleibt in der Zone des Termins, Zeile „Bei dir: …“ (`appointment-zone-preview`) zeigt die Umrechnung vorab.
- Zone der Person = Zone des Browsers (PO 2026-12-17). `UTC` vom Browser gilt als gültige Zone, nicht als unbekannt.
- Keine neue Komponente, keine Tokens, keine Symbole. S14 hat dafür den optionalen Schlüssel `zone_preview` in `form()` (Ausgabe ohne ihn unverändert). `check.py` verlangt die Wörter „Normal“ und „Ohne Berechtigung“ am Zeilenanfang der Nicht-zutreffend-Liste, im Rahmentext; bei Umbruch mitten im Ausdruck auf Mobil schlägt die Prüfung fehl.
- „Als Nächstes“ (S105) ist nicht gezeichnet; die Umsetzung (#285) ergänzt dort dieselbe Zusatzzeile.

## S143 Termin löschen (#288)
- `S143-termin-loeschen.{excalidraw,svg}`, elf Bildschirme je Rahmen: Menü „…“ mit aktivem „Löschen“ (Termin geplant, Termin abgesagt), Bestätigungsdialog (geplant, abgesagt, Variante mit Hinweis zur Wiederherstellbarkeit, Laden, Fehler, nicht mehr verfügbar), Terminliste nach dem Löschen (Statusmeldung „Termin gelöscht“, auch als Leerzustand), Detail „nicht gefunden“. „Leer“ im Dialog nicht zutreffend.
- Das Skript lädt S15 (`MENU_ITEMS`, `draw_menu`, `dialog`, `stack_body`, `detail_factory`) und über dessen `sd`/`tl` Detail, Liste und `write_wireframe`; keine neue Komponente, keine neuen Tokens oder Symbole.
- **Vorschlag (PO prüft im PR):** Löschen und Absagen unterscheiden sich in Menü (eigene Erklärung), Dialogtitel, Gefahr-Button („Termin löschen“) und Text; der Löschen-Dialog bietet den Textlink „Stattdessen absagen“ (bei abgesagtem Termin entfällt er). Hinweis „30 Tage wiederherstellbar“ nur als Variante, erst mit #35 und nicht Teil der ersten Umsetzung (PO 2026-12-17). Beim Löschen wird niemand benachrichtigt (PO 2026-12-17), der Dialog erwähnt es nicht. Abgesagte Termine sind löschbar.
- Stolperstein: Zeilennummern in den Anmerkungen von Hand pflegen (Liste nach dem Löschen ist Zeile 9).

## S18 Antwort setzen und ändern (#131)
- `S18-antwort-setzen.{excalidraw,svg}`, 19 Bildschirme je Rahmen: Termin-Detail (noch nicht geantwortet hervorgehoben, zugesagt, abgesagt, Laden, Fehler, beim Speichern nicht mehr verfügbar, begonnen mit und ohne Antwort, Termin abgesagt, Nur Zeitpunkt, nicht gefunden), Terminzeile mit Statusbadge, Karte „Als Nächstes“ (noch nicht geantwortet, zugesagt, Laden, Fehler, nicht mehr verfügbar, begonnen, Nur Zeitpunkt). „Leer“ nicht zutreffend (ohne Antwort = „noch nicht geantwortet“).
- Antwortblock: „Zusage“ (check) und „Absage“ (x) als zwei Buttons, ein Tippen speichert (QA-005: eine Interaktion in Detail und Karte, zwei aus der Zeile). Gewählt: Zusage primär, Absage Gefahr (Rot bleibt der eigenen Absage), sonst sekundär. Nach Beginn oder bei abgesagtem Termin nur ein Statusbadge (Erfolg, Gefahr, neutral „Nicht geantwortet“) und „Der Termin hat begonnen.“ bzw. „… ist abgesagt.“. Die Terminzeile ist ein Link und trägt deshalb nur das Badge, keine Buttons.
- Technik: Das Skript lädt S239-termin-detail (`sd`) und nutzt dessen `tl`, `s9`, `s105`; es überschreibt `tl.trailing_size`/`tl.draw_trailing` der **eigenen** Modulinstanz (jedes `load()` erzeugt eine neue), die S239-Dateien bleiben unverändert. Beispieldaten der Zeilen brauchen den Schlüssel `answer` (`None`, `yes`, `no`).
- Keine neuen Tokens oder Komponenten (nicht Teil des Tasks). Als Lücke gemeldet: kein Button-Zustand „gewählt“ (aria-pressed) und keine Erfolgs-Variante in S105; die Zusage ist deshalb primär gefüllt. Gastpfad (#51) nur als Anmerkung, nicht gezeichnet.

## S30 Profil mit Anzeigename (#134)
- `S30-profil.{excalidraw,svg}`, zwölf Bildschirme je Rahmen: Profil normal, Konto-Menü geöffnet (Name, „Profil“, „Abmelden“), gespeichert (Statusmeldung) auch mit Sprachwechsel auf English, Speichern läuft, Fehler (Name leer, zu lang, Speichern fehlgeschlagen), Profil lädt (Skelett), Profil nicht ladbar, Leer (Konto ohne Namen), Ohne Berechtigung (abgemeldet, Weiterleitung). Das Skript lädt S239-terminliste (und über dessen `s9`/`s105`) und überschreibt `tl.layout_line`, weil `/profil` keinen aktiven Navigationspunkt hat.
- **Keine neue Komponente.** Das Konto-Menü aus S105 bekam den optionalen Parameter `account` (Name und Einträge) in `draw_app_frame`/`draw_account_menu`; Standardausgabe aller anderen Wireframes blieb byte-gleich. Neu: `draw(pen, x, y, part)` des App-Rahmens kennt `"frame"` und `"menu"`, damit das Menü **nach** dem Seiteninhalt über ihm gezeichnet werden kann (sonst deckt der Inhalt das Menü zu).
- **Namensgrenze:** 64 Zeichen, vom PO festgelegt (2026-12-18, Ticket 30 und 308; zuerst als Annahme 32 wie beim Teamnamen gezeichnet).
- **Vorschläge (PO prüft im PR):** Sprachauswahl mit „Browsersprache“, „Deutsch“, „English“ (Eigennamen); Fehler erst beim Absenden; Meldung „Profil gespeichert“ statt Weiterleitung; Hinweis zur Datensparsamkeit als Text unter dem Formular. Auswahlfeld mit Wert und Formular-Skelett sind im Story-Wireframe gezeichnet (S105 kennt das Auswahlfeld nur als Platzhalterwert).
- Geprüft: `check.py` grün, zweiter Lauf mit gleicher Prüfsumme, SVG mit `rsvg-convert` bei Mobil und Desktop angesehen.
## S19 Antwortübersicht (#132)
- `S19-antwortuebersicht.py` lädt `S239-termin-detail.py` und ersetzt dessen gestrichelten Platz „Antwortübersicht“ durch eine Karte „Antworten“ (Mobil/Tablet unter Nachrichten, Desktop rechte Spalte). Gruppenzeile je Zugesagt/Abgesagt/Offen als Button mit Symbol, Zahl, Winkel und alphabetischer Namensliste (spaltenweise, bis drei Spalten); über 500 Namen „und N weitere“; gestrichelte Pille für „Zeitweise“ (Story 55).
- Zustände: Normal (aufgeklappt; eingeklappt mit langer Liste), Leer (noch niemand geantwortet / Team mit einer Person, „Niemand“), Laden (Skelett), Fehler (Alert im Bereich), Ohne Berechtigung (= Seite „Termin nicht gefunden“), „Nur Zeitpunkt“ ohne Bereich.
- Symbole: `hourglass` (Offen) und `contrast` (Zeitweise) aus dem Entwurf fehlen in `icons.py`; ersatzweise `clock`, „Zeitweise“ ohne Symbol. Keine neuen Tokens oder S105-Komponenten.

## S15: Text im Absagen-Dialog (#374)
- `appointment-cancel-note` lautet jetzt „Du kannst die Absage später zurücknehmen. Das ist etwas anderes als Löschen: …“ (PO 2026-12-23), in S15 (`cancel_body`, Anmerkung) und `i18n/{de,en}/ui.ftl`. Nur S15 ändert sich, S143 bleibt byte-gleich (Konstanten `CANCELLED_NOTICE` u. a. unberührt).
- `appointment-edit-cancelled` („… lässt sich nicht mehr ändern“) bleibt, solange der Termin abgesagt ist, richtig; Vorschlag an den PO: auf „Nimm die Absage zurück, um ihn zu ändern“ weisen.

## S312 E-Mail-Adresse, Push, Bestätigung und Offline-Seite (#327)
- `S312-kanaele-einrichten.{excalidraw,svg}`, 36 Bildschirme je Rahmen: Zeilen 1–12 Profilkarte E-Mail (leer, ausstehend, erneut gesendet, bestätigt, Änderung mit Hinweis, Speichern läuft, Abschnitt lädt, Fehler ungültig / Mail nicht versandt / zu viele Mails / Speichern / Abschnitt nicht ladbar), 13–21 Karte Push (nicht aktiv, nicht unterstützt, iOS nur installiert, verweigert, aktiv, wird aktiviert, Fehler beim Aktivieren / Grenze von 10, Zeile 21: Meldung nach dem Entfernen), 22–26 Seite `/profil/email-bestaetigen` (lädt, bestätigt, Link ungültig, Fehler, abgemeldet), 27–28 Offline-Seite (de, en), 29–33 Bestätigungsdialog „Adresse entfernen“ (bestätigt, ausstehend mit Zusatzsatz, Laden, Fehler) und Seite danach, 34–36 Bestätigungsdialog „Gerät entfernen“ (Normal, Laden, Fehler). Zeilenverweise in den Anmerkungen zählen über die ganze Zeichnung; wer Zeilen einfügt, muss sie nachziehen.
- **Keine neue Komponente.** Karte mit Titel (Muster der leeren Teamliste aus S9), Statuszeile aus Badge und Satz und Skelett sind im Story-Wireframe gezeichnet. Fehlt: Symbol für Glocke/Gerät, daher trägt der Button „Auf diesem Gerät aktivieren“ keins.
- **Entscheidungen (PO prüft im PR):** „Adresse speichern“ ist deaktiviert, solange der Wert unverändert ist, weil `person.set_email` die Bestätigung auch bei gleicher Adresse zurücksetzt (#328). Nach einer Änderung bekommt die Person gar keine Mail, bis die neue Adresse bestätigt ist; der Hinweis sagt das vor dem Speichern. „Adresse entfernen“ und „Gerät entfernen“ fragen vorher in einem Bestätigungsdialog nach (PO 2026-12-23, zuerst ohne Rückfrage gezeichnet); PO bestätigte außerdem deaktiviertes Speichern bei unverändertem Wert und einheitlichen Text für ungültige Token. Alle ungültigen Token (abgelaufen, benutzt, fremd) zeigen denselben Text. Die Offline-Seite ist eine statische Datei ohne App-Rahmen, Sprache aus `navigator.language`.
- **Offene Frage (Geräte-Abo):** `push_subscription.list` liefert keinen Endpunkt (nur `id`, `user_agent`, `created_at`). „Aktiv auf diesem Gerät“ und „Gerät entfernen“ brauchen aber die Abo-`id` des Geräts; #331 beschreibt den Abgleich über den Endpunkt, den es so nicht gibt. Entweder `id` beim Anlegen lokal merken oder Operation erweitern; vor #331 klären.
- **Offene Frage (Geräteliste):** Bei 10 Abos kann die Person kein fremdes Gerät entfernen, weil die Seite keine Geräteliste zeigt (`push_subscription.list` könnte sie liefern). Nicht Teil der Story 312.
- **Stolpersteine:** `s105.draw_button` bricht Text nur ohne Symbol um (`width`); `button_row` setzt dafür `width`, wenn ein Button breiter als die Karte wäre, und die Beschriftung „Erneut senden“ ist kurz gehalten, damit ihr Symbol auf 320 px passt. `S30-profil.py` überschreibt beim Laden `tl.layout_line`; S312 setzt es danach neu.
- Geprüft: `check.py` grün, zweiter Lauf mit gleicher Prüfsumme, SVG mit `rsvg-convert` angesehen.
- **Wortwahl „entfällt“ (#392, Story #391):** Termin-Zustand „Entfällt“ (Badge), Aktion „Entfallen lassen“, Rücknahme „Wieder stattfinden lassen“ in S15, S18, S103, S105 (Badge, Dialogbeispiel, Symbolliste `ban`), S143 („Stattdessen entfallen lassen“) und S239 (Liste, Detail). „Zugesagt“/„Abgesagt“/„Zusage“/„Absage“ bleiben der Antwort vorbehalten (S18, S19; S19 unverändert). Fluent-Schlüssel unverändert (`appointment-cancel-*`, `appointment-reinstate-*`). Auf 320 px: Menü S15 bricht „Wieder stattfinden lassen“ um (`menu_layout` misst jetzt auch die Beschriftung), der Button im gestapelten Dialog bricht auf zwei Zeilen um und wächst mit. Geprüft: `check.py` grün, zweiter Lauf ohne Differenz. `docs/` (Glossar, M-003) nicht geändert.
- **S73 Terminnachrichten (#425, Stories 73, 74, 419, 420):** Bereich „Nachrichten“ im Termin-Detail, 28 Zeilen je Rahmen (Normal gemischt, Menüs Löschen/Melden, vier Systemnachrichten, Leer, Laden, Fehler, Eingabe mit Zähler, gesperrt, Dialoge Löschen und Melden, Zustände danach). Skript lädt `S15-…py` (liefert `sd`, `tl`, `s9`, `s105`, Dialograhmen). **Platz-Vorschlag:** Mobil/Tablet unter der Antwortübersicht, Desktop als eigene Zone unter beiden Spalten (PO prüft im PR). **Neue S105-Komponenten:** „Textbereich mit Zähler“ (`draw_counter_field`, Warnschwelle 90 %) und „Nachrichtenblase“ (`draw_chat_message`: fremd, eigen, gelöscht, System; `draw_bubble` liefert den Menü-Anker). Menü wird nach allen Zeilen gezeichnet, sonst überdecken spätere Blasen es. Symbol `flag` fehlt, ersatzweise `triangle-alert`. Stolpersteine: „#391“ in Beschriftungen zählt als Hex-Wert (`Story 391` schreiben); `check.py` sucht Zustandswörter je Rahmen im umbrochenen Text, daher Zustand am Anfang der Beschriftung nennen (sonst bricht „Ohne Berechtigung“ auf Mobil um); fetter Text wird breiter gesetzt als gemessen (`LABEL_RENDER_FACTOR` für Name neben Zeit).

## S35 Gelöschtes wiederherstellen (#409)
- `S35-geloeschtes-wiederherstellen.{excalidraw,svg}`: Seite „Papierkorb“ (`/papierkorb`; Normal mit Gruppe ein-/ausgeklappt, Meldungen Team/Termin zurückgeholt, Laden, Leer, Fehler, läuft, fehlgeschlagen, nicht mehr verfügbar, ohne Anmeldung), „Rückgängig“ in der Löschmeldung von Team (Teamliste) und Termin (Terminliste) mit je fünf Zuständen, beide Löschdialoge mit Hinweis auf die 30 Tage, Konto-Menü mit Eintrag „Papierkorb“.
- **Keine neue Komponente.** Gezeichnet im Story-Wireframe: Alert mit Aktionszeile (`draw_notice`, Textlinks statt Button), Zeile mit Gruppe (`draw_entry`). Vorschlag: Alert-Variante in S105, sobald ein dritter Verwender kommt. Keine neuen Tokens oder Symbole (`trash-2` für den Menüeintrag).
- **Entscheidungen (PO prüft im PR):** Zugang über das Konto-Menü (Link auf der Teamliste verworfen, Termine fehlten); Zeilen einer gemeinsamen Löschung sind gesperrt mit Link „Zuerst Team … zurückholen“ statt deaktiviertem Button; Meldung ohne Zeitgeber und nur mit „Rückgängig“ (kein Link zum Papierkorb, PO 2026-12-24); „ihn“ statt „es“ beim Termin. Wortwahl nach PO 2026-12-24: Alltagssprache („zurückholen“ statt „wiederherstellen“, „8 Einträge anzeigen“), je Text Vorschlag und Alternative im PR. Die Wörter Frist und Marke stehen nirgends (PO 2026-12-17), daher „30 Tage“.
- **Technik:** lädt S12, S143 und S30 als Module und überschreibt `tl.layout_line` (Rahmenzeile ohne Navigationspunkt); die Wortwahl „entfällt“ kommt aus S105/S143 (#392). Restzeit: Löschdatum + 30 Tage − „heute“ (14.12.2026).
- Geprüft: `check.py` grün, zweiter Lauf ohne Diff, SVG mit `rsvg-convert` angesehen.
## S38 Änderungsverlauf (#410)
- `S38-aenderungsverlauf.{excalidraw,svg}`, 21 Bildschirme je Rahmen: Termin (Zugang über das Menü „Weitere Aktionen“ aus S15, Normal, Akteur-Arten mit Platz für den Assistenten, Mehr laden normal/läuft/Fehler, Leer, Laden, Fehler, Nicht gefunden, Ohne Anmeldung) und Team (Zugang über vierte Aktion in der Teamliste, Normal, gelöscht/wiederhergestellt, Bündel zu- und ausgeklappt, Mehr laden, Leer, Laden, Fehler, Nicht gefunden).
- **Vorschläge (PO prüft im PR):** Termin-Verlauf als Unterseite `/termine/[id]/verlauf` mit Menüpunkt „Verlauf“ (an erster Stelle, ohne Zahl der Einträge), Team-Verlauf `/teams/[id]/verlauf` mit Icon-Button „Verlauf“ als vierter Aktion der Teamzeile (S10/S12). Zeile ist ein Satz („X hat den Termin geändert“) mit Zeitpunkt rechts (Mobil darunter), Bündel (gleiche `bundle_id`) als ausklappbare Zeile „3 Teams gelöscht“, Akteur-Arten als Satzteil („Eine Regel“, „Eine unbekannte Person“).
- **Aufbau:** Das Skript lädt S239-termin-detail, S15, S12 (und über S12 S10) und S30; `s10.ACTIONS` wird auf der von S12 geladenen Instanz um den Verlauf-Button erweitert. `tl.layout_line` wird überschrieben, damit Team-Bildschirme „Teams“ statt „Termine“ als aktiven Navigationspunkt nennen (Muster aus S30).
- **Antworten (PO 2026-12-24, Task #440):** Sätze „hat zugesagt“ / „hat abgesagt“ (Aktionen `response.accepted`/`response.declined`, Schlüssel `history-response-accepted`/`-declined`); ältere Einträge `response.set` zeigen „hat geantwortet“ (`history-response-set`). Beide Fassungen stehen im Wireframe nebeneinander. Das ersetzt die Festlegung vom 2026-12-23 („hat geantwortet“ ohne Wert); K-004 bleibt unberührt, weil der Aktionsname den Wert trägt.
- **Keine neue S105-Komponente, keine neuen Tokens.** Fehlendes Symbol `history`, ersatzweise `clock` (wie S19).
- Geprüft: `check.py` grün, zweiter Lauf mit gleicher Prüfsumme, SVG mit `rsvg-convert` bei Mobil, Tablet und Desktop angesehen.

## S25 Kanäle je Ereignisart einstellen (#133)
- `S25-kanaele-einstellen.{excalidraw,svg}`, zehn Bildschirme je Rahmen: Karte „Meldungen je Ereignis“ auf `/profil` (letzter Teil des Abschnitts „Benachrichtigungen“, S312 und S30 als gestrichelte Plätze): normal alle an, einzelne aus (mit Warnzeile, wenn beide Kanäle einer Ereignisart aus sind), gerade gespeichert, ohne Push-Abo, ohne bestätigte Adresse, weder noch, Laden (Skelett), Speichern läuft, Fehler beim Speichern, Liste nicht ladbar. „Ohne Berechtigung“ nicht zutreffend (Weiterleitung wie S30).
- Das Skript lädt S312 (`card`, `vstack`, `alert_part`, `button_row`, `framed`) und überschreibt danach `tl.layout_line`. Matrix: unter 480 px Kartenbreite Blöcke mit zwei Zeilen à 44 px, darüber Tabelle mit Spalten à 96 px.
- **Keine neue Komponente.** Auswahlkästchen aus S105 statt Schalter: sofortiges Speichern braucht keinen Switch. **Lücke:** S105 zeichnet die Checkbox nur ungewählt; „gewählt“ ist lokal in `draw_checkbox` gezeichnet (Meldung im PR, Folgetask im Komponentenprojekt möglich).
- **Entscheidungen (PO prüft im PR):** Kanal ohne Ziel bleibt bedienbar (Wahl wirkt, sobald ein Weg eingerichtet ist), Alert Info und Textlink zu den Karten darüber; nach Fehler springt das Kästchen zurück, Alert statt Wiederholen-Button; Fluent-Schlüssel `notify-pref-*`.
- **Offen:** M-004 nennt 15 Ereignisarten, S25 zeigt die drei des Planers; Gruppierung bei langer Liste (Mobil Blöcke) ist nicht gezeichnet.
- Operationsnamen `notification_preference.list|set` und die Prüfung im Zustelllauf sind Planungsstand (Task 394, 395); heute prüft der E-Mail-Rückfall nur die bestätigte Adresse, Task 395 muss ihn an die Einstellung binden.
