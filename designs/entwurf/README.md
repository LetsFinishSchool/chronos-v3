# Designentwurf: zwei Richtungen

Entwurf zu Ticket 210 (Teil von Ticket 209), nicht freigegeben. Zwei ausgearbeitete Gestaltungsrichtungen für Chronos, jede als klickbarer Prototyp mit Logo-Entwurf. Der Product Owner hat am 2026-12-13 Richtung A gewählt (siehe [Entscheidungen](#entscheidungen-des-product-owners-2026-12-13)); Tokens, Komponenten und Bildschirme werden in den Tasks #220 bis #229 umgesetzt. Funktionen der Seiten bleiben unverändert, nur das Aussehen und die Navigation sind neu.

| Richtung | Haltung in einem Satz |
|---|---|
| **A „Lagerfeuer“** | Chronos fühlt sich an wie der Kreis am Lagerfeuer: warm, weich und einladend, und trotzdem sieht man sofort, was als Nächstes ansteht. |
| **B „Kompass“** | Chronos ist ein klarer Kompass: kräftige Farbflächen, klare Kanten, jeder Bereich hat seinen festen Platz. |

## Öffnen

- **Direkt:** `richtung-a/index.html` oder `richtung-b/index.html` im Browser öffnen (läuft über `file://`, ohne Build und ohne Netzwerk).
- **Über einen lokalen Server:** `cd designs/entwurf && python3 -m http.server 8099`, dann <http://localhost:8099/richtung-a/> und <http://localhost:8099/richtung-b/>.
- **Zustände durchklicken:** Unten rechts öffnet der gestrichelte Knopf „Prototyp“ eine Steuerung, die nicht zum Entwurf gehört: alle Ansichten und Zustände, Umgebung „Staging“, „Speichern schlägt fehl“, „Umbenennen nicht berechtigt“. Die Zustände stehen auch in der Adresse, zum Beispiel `#/teams?teams=leer`, `#/teams?dialog=anlegen&fall=feldfehler-leer`, `#/termine?menu=mehr&env=staging`. Die Dialoge funktionieren wie in der App: Feldprüfung (leer, mehr als 32 Zeichen), Laden, Fehler, neue Namen erscheinen in der Liste.
- **Hell und Dunkel** folgen dem System (`prefers-color-scheme`), es gibt keinen Schalter. Zum Vergleich in den Entwicklerwerkzeugen des Browsers „Rendering → prefers-color-scheme“ umstellen.
- **Screenshots:** [`screens/index.html`](screens/index.html) zeigt alle 17 Ansichten beider Richtungen und 7 Ansichten des Ausblicks Termine (nur A) in 320, 768 und 1280 px, hell und dunkel (242 Bilder).

## Vergleich

| | A „Lagerfeuer“ | B „Kompass“ |
|---|---|---|
| **Farben** | Warmes Sandweiß als Seitengrund, im Dunkelmodus Glutschwarz (warmes Braunschwarz). Marke bleibt Purple 600 (wie bisher), dazu Aprikose als warme Hervorhebung. Verlauf Violett → Rosé → Aprikose nur als Dekor. | Warmes Steingrau, im Dunkelmodus Nachtviolett. Marke wird tiefes Tintenviolett (`ink.700`), Kopfleiste und Seitenköpfe als kräftige Farbfläche (`bg.inverse`), Safran als Markierung und Hauptaktion. |
| **Formen** | Rund und weich: Radien 20 und 28 px, Buttons als Pillen, weiche warme Schatten, schwebende Leiste und Seitenleiste als Karte. | Klar und kantig: Radien 8 und 16 px, Karten mit feinem Rand, Inhalt greift in die Farbfläche des Kopfes hinein (Kopf und Inhalt als ein Block). |
| **Typografie** | Nunito (rund, freundlich) für Überschriften, Navigation und Wortmarke, Inter für Fließtext. Überschriften ExtraBold. | Nur Inter, kräftig: Display 56 px ExtraBold, enger Zeichenabstand, Abschnittsmarken in Großbuchstaben (`overline`). |
| **Bewegung** | Weich mit leichtem Nachschwingen (`easing-soft`): Ansicht steigt auf, Sheet gleitet ein, Karten der Startseite schweben. | Kurz und gerade (`easing-standard`), ohne Nachschwingen; die Kompassnadel dreht sich beim Start ein. |
| **Navigation** | Handy: schwebende Leiste unten (Termine, Teams, Nachrichten, Mehr). Tablet: Rail links. Desktop: Seitenleiste mit Gruppen „Planen“ und „Gemeinsam“. | Handy: Dock unten (Termine, Teams, Menü mit Kacheln aller Bereiche). Tablet: Reiter in der Kopfleiste mit „Mehr“. Desktop: alle Bereiche als Reiter. |
| **Stärken** | Trifft „warm, weich, locker, freundlich, nahbar, nicht technisch“ am deutlichsten. Wiedererkennung durch die bisherige Markenfarbe. Seitenleiste mit Gruppen wächst mit weiteren Bereichen (Assistent, Papierkorb, Kosten) ohne Umbau. | Trifft „kräftig, strukturiert, fokussiert, professionell, aufgeräumt“ am deutlichsten. Keine neue Schrift. Sehr klare Orientierung: die Farbfläche zeigt immer, wo man ist. Kachelmenü zeigt auf dem Handy alle Bereiche auf einen Blick. |
| **Schwächen** | Neue Schrift (Nunito, 39 KB) und mehr Dekor (Schatten, Verlauf, Formen) bedeuten mehr Pflege und eine Änderung an K-012. Die weiche Form kann bei dichten Listen (später Termine) Platz kosten. | Wirkt kühler und strenger, „weich“ und „locker“ kommen kaum vor. Die Reiterleiste ist bei 1280 px mit fünf Bereichen fast voll; jeder weitere Bereich braucht wieder „Mehr“. Im Dunkelmodus ist die Farbfläche weniger deutlich vom Seitengrund getrennt. Markenfarbe ändert sich. |

### Startseiten im Vergleich (1280 px, hell)

| A „Lagerfeuer“ | B „Kompass“ |
|---|---|
| ![A: Startseite abgemeldet](screens/richtung-a/start-abgemeldet-1280-hell.png) | ![B: Startseite abgemeldet](screens/richtung-b/start-abgemeldet-1280-hell.png) |
| ![A: Startseite angemeldet](screens/richtung-a/start-angemeldet-1280-hell.png) | ![B: Startseite angemeldet](screens/richtung-b/start-angemeldet-1280-hell.png) |
| ![A: Teamliste mobil dunkel](screens/richtung-a/teams-gefuellt-320-dunkel.png) | ![B: Teamliste mobil dunkel](screens/richtung-b/teams-gefuellt-320-dunkel.png) |

## Rückmeldung des Product Owners (2026-12-13)

Richtung A „Lagerfeuer“ gefällt deutlich besser, B „Kompass“ nicht. Die Animation der Startseite für Abgemeldete (schwebende Karten) soll bleiben. Gewünscht war außerdem ein Blick darauf, wie Termine in A aussehen könnten: siehe [Ausblick Termine](#ausblick-termine-richtung-a).

## Empfehlung: Richtung A „Lagerfeuer“

1. **Sie löst die Rückmeldung am direktesten.** Die ersten Gestaltungsziele heißen „modern, locker, fluide, weich, warm“; A setzt genau dort an (warme Neutraltöne statt Blaugrau, runde Formen, weiche Bewegung, freundliche Schrift) und bleibt durch eine ruhige Inhaltsspalte, klare Gruppen und eine einzige Hauptaktion je Seite fokussiert.
2. **Die Navigation wächst mit.** Termine werden der Hauptpunkt, weitere Bereiche kommen dazu (Terminfindungen, Veranstaltungen, Nachrichten, später Assistent, Papierkorb). Die Seitenleiste nimmt sie in Gruppen auf; Leiste und Rail bleiben bei vier Punkten plus „Mehr“. In B ist die Reiterleiste schon jetzt fast voll.
3. **Wiedererkennung.** A behält Purple 600 als Markenfarbe und nimmt die Farben des bisherigen Landing-Verlaufs (Violett, Rosé, Orange) im Logo und im Dekor auf. B wechselt die Markenfarbe.
4. **Kosten sind überschaubar.** Die neue Schrift ist eine Datei (39 KB, OFL); alle Farben bestehen den Kontrasttest mit Abstand (kleinster Textwert 4,76 : 1).

Aus B lohnt sich zu übernehmen, falls A gewählt wird: die Abschnittsmarken in Großbuchstaben (`overline`) für dichte Seiten und das Kachelmenü „Alle Bereiche“ als Inhalt von „Mehr“, sobald dort mehr als vier Punkte stehen.

## Ausblick Termine (Richtung A)

Auf Wunsch des Product Owners zeigt Richtung A zusätzlich, wie der Bereich Termine aussehen könnte. Das ist **nicht Teil von Ticket 210** und kein fertiger Entwurf der Stories, sondern ein Vorschlag für die Wireframe-Tasks S14 (Termin anlegen) und S19 (Antwortübersicht) und die Stories zu Terminen. Im Prototyp bleibt der Platzhalter „Noch keine Termine“ der Standard; der Ausblick wird über den gestrichelten Link auf der Startseite, die Prototyp-Steuerung oder die Adresse eingeschaltet: `#/termine?ausblick=termine`, Detail `#/termin?id=leiterrunde`. Alle Daten sind erfunden.

| Ansicht | Grundlage | Gestaltung |
|---|---|---|
| **Startseite Termine** | Z-001, Story 18 („mit wenigen Interaktionen“) | „Als Nächstes“ zeigt den nächsten Termin mit großer Datumskachel und den drei Antwortknöpfen direkt auf der Startseite: Antworten ohne die Seite zu wechseln. Daneben die Zahl offener Rückmeldungen. Darunter die Agenda nach Wochen gruppiert, jede Zeile mit Datumskachel, Zeit, Ort, Team und eigener Antwort als Abzeichen (Symbol und Text). Fristen tragen eine Fahne und keine Antwort, abgesagte Termine sind durchgestrichen und markiert. |
| **Termin-Detail** | Stories 15, 18, 19, 55, 73 | Wann und wo, Beschreibung; „Deine Antwort“ mit Zusagen, Zeitweise, Absagen; bei „Zeitweise“ ein Feld „Wann bist du dabei?“ (Freitext, Frage aus Feature 55). Antworten mit Zahlen und Namen je Gruppe (zugesagt, zeitweise, abgesagt, offen). Nachrichten am Termin als Verlauf mit Eingabefeld. Bearbeiten und Termin absagen; ein abgesagter Termin zeigt einen Hinweis, schließt die Rückmeldung und lässt sich wiederherstellen (M-003). Ab 1280 px zweispaltig (`size.wide-max`). |
| **Termin anlegen** | Story 14, Wireframe-Task 130 | Art als zwei Kacheln (Treffen mit Rückmeldung, Frist oder Marke ohne Rückmeldung; bei Frist entfällt das Ende), Titel, Team, Datum, Beginn, Ende, Ort und Beschreibung optional. Feldfehler für Titel und Datum. Unter 768 px als Bottom Sheet. Nach dem Anlegen öffnet das Detail. |

Gewählte Antworten sind nie nur an der Farbe erkennbar: dicker Rahmen, getönte Fläche, fette Schrift, farbiges Symbol und `aria-pressed`. Neue Symbole: `map-pin`, `clock`, `flag` (Frist), `contrast` (zeitweise), `hourglass` (offen), `send`, `chevron-left`, `calendar-plus`, `ban` (abgesagt).

| | 320 px | 1280 px |
|---|---|---|
| Startseite Termine | ![Ausblick Termine mobil](screens/richtung-a/ausblick-termine-320-hell.png) | ![Ausblick Termine Desktop](screens/richtung-a/ausblick-termine-1280-hell.png) |
| Termin-Detail | ![Termin-Detail mobil dunkel](screens/richtung-a/ausblick-termin-320-dunkel.png) | ![Termin-Detail Desktop](screens/richtung-a/ausblick-termin-1280-hell.png) |

Neue Texte des Ausblicks (Vorschlag, de): „Demnächst“, „Rückmeldungen offen“, „Deine Antwort“, „Zusagen“, „Zeitweise“, „Absagen“, „Zugesagt“, „Abgesagt“, „Antwort offen“, „Wann bist du dabei?“, „Antworten“, „Nachrichten“, „Nachricht schreiben“, „Senden“, „Termin anlegen“, „Termin bearbeiten“, „Art“, „Treffen“, „mit Rückmeldung“, „Frist oder Marke“, „ohne Rückmeldung“, „Titel“, „Datum“, „Beginn“, „Ende“, „Ort“, „Beschreibung“, „(optional)“, „Bitte einen Titel eingeben.“, „Bitte ein Datum wählen.“, „Termin absagen“, „Termin abgesagt“, „Dieser Termin wurde abgesagt. Rückmeldungen sind geschlossen.“, „Wiederherstellen“, „Fristen und Marken sammeln keine Rückmeldungen ein.“, „Frist“, „Offen“, „Niemand“, „Noch keine Nachrichten. Rückfragen zum Termin bleiben hier beim Termin.“, „Bearbeiten“, „Wann und wo“ und „Nachricht“ (nur für Hilfstechnik), „zum Beispiel ab 20 Uhr“, „1 Rückmeldung offen“, „gerade eben“, „Diese Woche“, „Nächste Woche“, „Vergangen“, „Team“, „bis {Uhrzeit}“, „ab {Uhrzeit}“. Schlüssel und englische Texte entstehen mit den Stories.

## Navigation

Bereiche: **Termine** (Hauptpunkt, im Prototyp ein Platzhalter), **Teams**, **Konto** (Menü mit Einstellungen und Abmelden) und die kommenden Bereiche aus `docs/req42/03-scope/SC-002-im-und-nicht-im-scope.md`: **Terminfindungen** (F-006), **Veranstaltungen** (F-004), **Nachrichten** (Terminnachrichten, F-010) und **Einstellungen** (Benachrichtigungen, Kalender-Feed, Sprache). Kommende Bereiche öffnen im Prototyp eine Seite „Kommt bald“; in Produktion zeigt die Navigation nur vorhandene Bereiche (Entscheidung 2026-12-13). Die Navigation steht auf jeder Seite für Angemeldete; die Zählung gilt deshalb von jeder Seite aus.

### A „Lagerfeuer“: je Größe eigens entworfen

- **Handy (bis 767 px): schwebende Leiste unten.** Vier Ziele in Daumenreichweite: Termine, Teams, Nachrichten (häufig, später mit Zähler) und „Mehr“. „Mehr“ öffnet ein Sheet über der Leiste mit Terminfindungen, Veranstaltungen, Einstellungen; die Leiste bleibt sichtbar, „Mehr“ schließt es wieder. Konto als Symbol oben rechts in der Kopfzeile, weil es selten gebraucht wird.
- **Tablet (ab 768 px): Rail links.** Dieselben vier Ziele senkrecht mit Beschriftung, Bildmarke oben, Konto unten; „Mehr“ öffnet ein Menü neben der Rail. Die Rail spart Höhe (Tablets quer) und hält die Ziele an derselben Stelle wie auf dem Handy, nur gedreht.
- **Desktop (ab 1280 px): Seitenleiste.** Alle Bereiche direkt sichtbar, in Gruppen „Planen“ (Termine, Terminfindungen, Veranstaltungen) und „Gemeinsam“ (Teams, Nachrichten), Einstellungen und Konto unten. Platz ist da, also braucht es kein „Mehr“.

### B „Kompass“: je Größe eigens entworfen

- **Handy (bis 767 px): Dock unten.** Drei breite Ziele: Termine (Hauptpunkt, breiter), Teams und „Menü“. „Menü“ zeigt alle Bereiche als Kacheln über dem Dock. Konto als Symbol in der Kopfleiste.
- **Tablet (ab 768 px): Reiter in der Kopfleiste.** Termine, Teams, Nachrichten und „Mehr“ (Terminfindungen, Veranstaltungen, Einstellungen); Konto rechts mit Beschriftung.
- **Desktop (ab 1280 px): alle Bereiche als Reiter**, Einstellungen als Symbol neben „Konto“.

### Nachweis: höchstens zwei Klicks

Klicks von jeder Seite für Angemeldete bis zum Ziel. „Konto“ ist ein Menü; gezählt ist das Öffnen (1) und „Abmelden“ darin (2).

| Bereich | A Handy | A Tablet | A Desktop | B Handy | B Tablet | B Desktop |
|---|---|---|---|---|---|---|
| Termine (Startseite) | 1 (Leiste) | 1 (Rail) | 1 (Seitenleiste) | 1 (Dock) | 1 (Reiter) | 1 (Reiter) |
| Teams | 1 (Leiste) | 1 (Rail) | 1 (Seitenleiste) | 1 (Dock) | 1 (Reiter) | 1 (Reiter) |
| Nachrichten | 1 (Leiste) | 1 (Rail) | 1 (Seitenleiste) | 2 (Menü → Kachel) | 1 (Reiter) | 1 (Reiter) |
| Terminfindungen | 2 (Mehr → Eintrag) | 2 (Mehr → Eintrag) | 1 (Seitenleiste) | 2 (Menü → Kachel) | 2 (Mehr → Eintrag) | 1 (Reiter) |
| Veranstaltungen | 2 (Mehr → Eintrag) | 2 (Mehr → Eintrag) | 1 (Seitenleiste) | 2 (Menü → Kachel) | 2 (Mehr → Eintrag) | 1 (Reiter) |
| Einstellungen | 2 (Mehr oder Konto → Eintrag) | 2 (Mehr oder Konto → Eintrag) | 1 (Seitenleiste) | 2 (Menü oder Konto → Eintrag) | 2 (Mehr oder Konto → Eintrag) | 1 (Symbol) |
| Konto: Menü öffnen | 1 | 1 | 1 | 1 | 1 | 1 |
| Konto: Abmelden | 2 | 2 | 2 | 2 | 2 | 2 |

Der aktive Bereich ist nie nur an der Farbe erkennbar: Er hat eine eigene Fläche oder einen Balken, fette Schrift und `aria-current="page"`; liegt er hinter „Mehr“ oder „Menü“, ist dieser Punkt markiert.

## Startseiten

- **Abgemeldet:** Name, Claim „Termine im Leitungsteam planen und Rückmeldungen einholen.“ und „Anmelden“. Der Claim steht **nur hier**. Die Hinweise nach fehlgeschlagener oder abgelehnter Anmeldung und nach dem Abmelden stehen über dem Button (Zustände über die Prototyp-Steuerung).
- **Angemeldet: Vorschlag „Termine“ ist die Startseite.** Sie trägt heute schon und wächst mit: oben „Als Nächstes“ (heute der Hinweis „Noch keine Termine“, später der nächste Termin und offene Rückmeldungen), darunter „Meine Teams“ mit bis zu vier Teams und „Alle Teams“. Kommen Termine, wird „Als Nächstes“ zur Liste und die Teams rücken nach unten (A) bzw. in die rechte Spalte (B, Desktop). Ein eigener Menüpunkt „Start“ entfällt, das Logo führt hierher (abgemeldet zur Startseite für Abgemeldete). Kein Claim.

## Inhalt mittig

Ab 768 px steht der Inhalt in einer mittigen Spalte von **`size.content-max` = 720 px** (neues Layoutmaß, `size.text-max` = 576 px bleibt die Grenze für Fließtext). Begründung: 576 px Lesespalte + zweimal 32 px Innenabstand einer Karte + Platz für eine Zeilenaktion (44 px + 16 px); zwei Kacheln passen nebeneinander, Teamnamen mit 32 Zeichen bleiben einzeilig. In A sitzt die Spalte mittig im Raum neben der Seitenleiste, in B mittig unter der Kopfleiste; B nutzt für die zweispaltige Startseite und die Kopfleiste `size.page-max` = 1120 px. Einzelheiten in [token-vorschlag.md](token-vorschlag.md).

## Teamliste und Dialoge

Alle Zustände wie in der App: gefüllt (mit Statusmeldung „Team umbenannt“), leer (mit „Erstes Team anlegen“), laden (Skelett plus „Lädt …“ für Hilfstechnik, „Team anlegen“ deaktiviert), Fehler (mit „Erneut versuchen“). Dialoge „Team anlegen“ und „Team umbenennen“ mit Feldfehler (leer, zu lang), Speichern (Button „Lädt …“, Feld und Abbrechen deaktiviert), Speichern fehlgeschlagen und „nicht berechtigt“. Unter 768 px als Bottom Sheet, darüber mittig. Alle Texte stammen aus `i18n/de/ui.ftl`.

## Logo

Je Richtung ein Entwurf als SVG mit Pfaden (auch die Wortmarke ist in Konturen umgewandelt, keine Textelemente, keine Pixelbilder). Erzeugt mit `tools/logos.py`.

| | A „Lagerfeuer“: Glutbogen | B „Kompass“: Nadel auf Kachel |
|---|---|---|
| Idee | Ein offenes Zifferblatt, zugleich ein „C“, mit Zeiger auf einen Glutpunkt: Zeit, Wärme, ein Moment, auf den alle zusteuern. | Eine Kompassnadel, die zugleich Uhrzeiger ist, auf einer kräftigen Kachel: Orientierung und Zeit. |
| Bildmarke | ![](logo/richtung-a/bildmarke.svg) | ![](logo/richtung-b/bildmarke.svg) |
| Bild- und Wortmarke hell | ![](logo/richtung-a/logo-hell.svg) | ![](logo/richtung-b/logo-hell.svg) |
| Bild- und Wortmarke dunkel | `logo/richtung-a/logo-dunkel.svg` | `logo/richtung-b/logo-dunkel.svg` |
| Einfarbig | `logo-einfarbig-hell.svg`, `logo-einfarbig-dunkel.svg` | `logo-einfarbig-hell.svg`, `logo-einfarbig-dunkel.svg` |
| Favicon 32 px | ![](logo/richtung-a/favicon.svg) `favicon.svg` (Bogen und Zeiger dicker) | ![](logo/richtung-b/favicon.svg) `favicon.svg` (Ring und Nadel dicker) |
| Mit Staging-Band | ![](logo/richtung-a/logo-hell-staging.svg) | ![](logo/richtung-b/logo-hell-staging.svg) |

**Altes Logo (Referenz, nur Pixelbild):** `logo/alt/icon-512.png`, unverändert aus `frontend/public/icons/icon-512.png` des öffentlichen Repositorys `Silverminer007/chronos-root` (Waage mit zwei Kalendern, 512 px). `logo/alt/staging.svg` legt das Staging-Band darüber und verlinkt das Pixelbild (nicht eingebettet); weil Browser in einem als Bild eingebundenen SVG keine verlinkten Dateien laden, zeigt die Tabelle die gerenderte Fassung `logo/alt/staging.png` (`rsvg-convert staging.svg -o staging.png`). Bei 32 px ist die Waage kaum noch zu erkennen; als Favicon taugt es nur eingeschränkt.

| Produktion | Staging |
|---|---|
| ![Altes Logo](logo/alt/icon-512.png) | ![Altes Logo mit Staging-Band](logo/alt/staging.png) |

**Staging-Band:** ein Band in voller Breite über dem Logo, Schrift „STAGING“ fett und gesperrt, Farbe `bg.staging` mit `text.on-staging` (mindestens 4,5 : 1 in beiden Modi). In Produktion fehlt das Band, das Logo rückt nach oben. Im Prototyp schaltet die Prototyp-Steuerung oder `env=staging` in der Adresse um; Screenshots `staging-angemeldet` und `staging-abgemeldet`. Woher die App die Umgebung kennt, ist eine Frage der Umsetzung (zum Beispiel eine Einstellung im Helm-Chart).

## Vorgaben aus K-012

| Vorgabe | Umsetzung im Entwurf |
|---|---|
| Hell und Dunkel nur über `prefers-color-scheme`, beide gestaltet | Beide Richtungen haben eigene Dunkelwerte (warm bzw. violettstichig), kein Schalter. |
| Kontrast 4,5 : 1 (Text), 3 : 1 (Bedienelemente, Symbole), beide Modi | Alle Paare gemessen, keine Unterschreitung: [token-vorschlag.md](token-vorschlag.md), Werte auch in `richtung-*/tokens.json` unter `$extensions`. Neu berechnen mit `node designs/entwurf/tools/tokens.mjs --check`. |
| Farbe nie allein | Aktiver Navigationspunkt mit Fläche, Rahmen oder Balken und fetter Schrift; Alerts und Feldfehler mit Symbol und Text. |
| Sichtbarer Fokus | Fokusrahmen 2 px in `focus.ring`, auf der Farbfläche von B in `focus.on-inverse`. |
| Zielgröße mindestens 24 × 24 px | Buttons, Felder und Symbol-Buttons 44 px (`size.control`), Schließen-Knöpfe in Hinweisen 32 px, Navigationsziele 56 bis 64 px. |
| 320 px ohne horizontales Scrollen | Geprüft für alle Ansichten mit `tools/pruefen.mjs`. |
| Lucide in 16, 20, 24 px | Nur diese Größen (`size.icon-*`), Strich fest 2 px. Neue Symbole siehe unten. |
| Bewegung respektiert `prefers-reduced-motion` | Alle Übergänge und Animationen stehen unter `@media (prefers-reduced-motion: no-preference)`, `gemeinsam/basis.css` schaltet sie sonst zusätzlich ab. |
| Alles aus Tokens, keine Hex-Werte im Markup | Farben, Abstände, Radien und Schriften (Familie, Größe, Gewicht, Zeilenhöhe, Zeichenabstand) als `var(--…)`. `grep -rnE '#[0-9a-fA-F]{3,8}\b' designs/entwurf/richtung-*/*.html designs/entwurf/richtung-*/*.css` findet nichts; die Werte stehen nur in der erzeugten Token-Datei `richtung-*/tokens/tokens.css`. Feste Werte haben nur Maße einzelner Bauteile und des Dekors (Breite der Menüs, Höhe von Zeilen und Navigationszielen, Größe der Hintergrundformen); sie werden bei der Übernahme zu Maßen der Komponenten, nicht zu Tokens. |

### Neue Symbole (Lucide, Begründung)

Neu gegenüber K-012 Abschnitt 5, alle aus Lucide, nur in 16, 20 und 24 px: `calendar` (Termine), `vote` (Terminfindungen: Abstimmung), `tent` (Veranstaltungen: Lager und Fahrten im Jugendverband), `users` (Teams), `message-circle` (Nachrichten), `settings` (Einstellungen), `ellipsis` (Mehr, A), `layout-grid` (Menü, B), `log-in` und `log-out` (Anmelden, Abmelden), `chevron-right` (Weiterleitung „Alle Teams“, Konto-Menü), `arrow-right` (Hauptaktion der Startseite), `sparkles` (Rückfall für „Kommt bald“). Sie kommen über das Design-System-Ticket der gewählten Richtung in K-012.

## Neue Texte (Vorschlag für die Kataloge)

Vorhandene Texte stammen aus `i18n/de/ui.ftl`. Neu sind nur Navigation, Startseite und Platzhalter:

| Schlüssel | Deutsch | Englisch |
|---|---|---|
| `nav-main` | Hauptnavigation | Main navigation |
| `nav-appointments` | Termine | Appointments |
| `nav-scheduling` | Terminfindungen | Scheduling polls |
| `nav-events` | Veranstaltungen | Events |
| `nav-teams` | Teams | Teams |
| `nav-messages` | Nachrichten | Messages |
| `nav-settings` | Einstellungen | Settings |
| `nav-more` | Mehr | More |
| `nav-menu` (B) | Menü | Menu |
| `nav-all-areas` (B) | Alle Bereiche | All areas |
| `nav-group-plan` (A) | Planen | Plan |
| `nav-group-together` (A) | Gemeinsam | Together |
| `skip-to-content` | Zum Inhalt | Skip to content |
| `home-next` | Als Nächstes | Up next |
| `home-next-empty-title` | Noch keine Termine | No appointments yet |
| `home-next-empty-text` | Sobald dein Team Termine plant, siehst du hier, was als Nächstes ansteht. | As soon as your team plans appointments, you will see what's next here. |
| `home-teams-all` | Alle Teams | All teams |
| `area-soon-title` | Kommt bald | Coming soon |
| `area-soon-text` | Dieser Bereich ist eingeplant und kommt mit einer der nächsten Versionen. | This area is planned and will arrive in one of the next versions. |
| `env-staging` | Staging | Staging |

## Neue Komponenten (Vorschlag)

Die gewählte Richtung braucht diese Komponenten zusätzlich zu S105: Navigationsleiste unten bzw. Dock (Handy), Rail (A, Tablet), Seitenleiste mit Gruppen (A, Desktop), Reiterleiste in der Kopfleiste (B), Menü „Mehr“ als Sheet bzw. Kachelmenü, Konto-Menü, Seitenkopf mit Farbfläche (B), Team-Kachel bzw. Teamzeile mit Initiale, Hinweis „Kommt bald“ (nur Prototyp), Staging-Band am Logo. Für A entstehen sie in #223, #225 und #226 sowie als Wireframe-Komponenten in #229.

## Entscheidungen des Product Owners (2026-12-13)

1. **Richtung:** A „Lagerfeuer“. B „Kompass“ bleibt hier als Vergleich stehen.
2. **Logo:** neue Marke „Glutbogen“ aus A mit Favicon und Staging-Band (#225).
3. **Startseite für Angemeldete = Termine** mit „Als Nächstes“ und „Meine Teams“ (#227).
4. **Navigation:** nur vorhandene Bereiche (Termine, Teams, Konto), keine Platzhalter „Kommt bald“ in Produktion; weitere Bereiche kommen mit ihren Features dazu (#226).
5. **Markenfarbe, Schrift, Layoutmaß, Symbole, Texte:** wie in A vorgeschlagen (Purple 600, Nunito für Überschriften, `size.content-max` 720 px); Tokens und Tokentest in #221, Schriften in #222, Basiskomponenten in #223.
6. **K-012 und Entwurfsregeln** werden in `docs/` angepasst (#220), Wireframes folgen in #229. Die Instanzkennzeichnung für das Staging-Band kommt aus #224.
7. **Ausblick Termine** ist Anregung für die Wireframe-Tasks #130 (S14) und #132 (S19), keine Vorgabe.

## Aufbau und Werkzeuge

| Pfad | Inhalt |
|---|---|
| `richtung-a/`, `richtung-b/` | Prototyp (`index.html`, `style.css`; in A dazu `termine.js` für den Ausblick Termine), Token-Vorschlag (`tokens.json`, nur Änderungen und Ergänzungen) und daraus erzeugte CSS-Variablen (`tokens/tokens.css`) |
| `gemeinsam/` | Verhalten beider Prototypen (`prototyp.js`), Grundstil (`basis.css`), Lucide-Symbole als Daten (`icons.js`), Schriften |
| `logo/` | Logo-Entwürfe je Richtung, altes Logo mit Staging-Band |
| `screens/` | Screenshots aller Ansichten, Übersicht `index.html` |
| `token-vorschlag.md` | Token-Änderungen beider Richtungen mit allen Kontrastwerten |
| `tools/tokens.mjs` | CSS-Variablen und Kontrastwerte erzeugen; `--check` prüft ohne zu schreiben |
| `tools/icons.mjs` | `gemeinsam/icons.js` aus `frontend/node_modules/@lucide/svelte` erzeugen |
| `tools/logos.py` | Logos erzeugen (braucht fontTools und die statischen Fontsource-Schnitte, siehe Kopf der Datei) |
| `tools/pruefen.mjs` | Prüfung (horizontales Scrollen, Anfragen nach außen, Konsolenfehler, `file://`) und Screenshots; braucht `cd frontend && npm ci && npx playwright install chromium` |

## Lizenzen

- **Inter** (`gemeinsam/schriften/inter-latin-wght.woff2`): SIL Open Font License 1.1, Wortlaut in `gemeinsam/schriften/OFL-inter.txt`. Quelle: Fontsource `@fontsource-variable/inter` 5.3.2, Teilmenge Latin.
- **Nunito** (`gemeinsam/schriften/nunito-latin-wght.woff2`): SIL Open Font License 1.1, Wortlaut in `gemeinsam/schriften/OFL-nunito.txt`. Quelle: Fontsource `@fontsource-variable/nunito` 5.3.1, Teilmenge Latin.
- **Lucide** (Symbole in `gemeinsam/icons.js`): ISC, Wortlaut in `gemeinsam/LICENSE-lucide.txt`. Quelle: `@lucide/svelte` 1.89.0 aus `frontend/`.
- **Altes Logo** (`logo/alt/icon-512.png`): aus dem eigenen Vorgängerprojekt chronos-root, unverändert, nur als Referenz.
- Die Wortmarken der neuen Logos sind Konturen aus Nunito (A) und Inter (B); die OFL erlaubt das für Logos.
