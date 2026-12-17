---
title: K-012 Design-System und Barrierefreiheit
status: freigegeben
freigegeben-am: 2026-12-13
freigegeben-von: Product Owner
quellen: [req42 QA-005, RB-011, DoD in ticket-typen.md, ADR-007, ADR-009, ADR-010]
---

# K-012: Design-System und Barrierefreiheit

**Ziel:** Jede Oberfläche sieht gleich aus, erfüllt WCAG 2.2 Stufe AA und ist ab 320 px Breite bedienbar ([QA-005](../../req42/06-qualitaet/QA-005-bedienbarkeit-mobil.md)). Farben, Abstände und Schriften werden nirgends neu festgelegt, sondern kommen aus Tokens.

## 1. Tokens
- Quelle der Werte: `designs/tokens/tokens.json` (W3C-Design-Token-Format). Die Datei wird von Hand gepflegt; Änderungen gehen durch den Kontrasttest (Abschnitt 3).
- Zwei Ebenen: **Primitives** (Farbskalen) und **semantische Tokens** je Modus `light` und `dark` (`bg.*`, `text.*`, `border.*`, `brand.*`, `status.*`, `focus.ring`), dazu `overlay.scrim` mit einem Wert für beide Modi. Komponenten und Wireframes verwenden nur semantische Tokens, nie Primitives oder Hex-Werte.
- Erscheinungsbild: Richtung „Lagerfeuer“ (**entschieden, PO 2026-12-13**): warme Sand- und Glutschwarztöne, Marke Purple, Aprikose als Hervorhebung, runde Formen.
- Semantische Tokens für eigene Flächen und Markierungen:
  - `bg.accent` mit `text.on-accent`: warme Hervorhebung (etwa „Als Nächstes“, Zähler).
  - `bg.staging` mit `text.on-staging`: Band, das eine Staging-Instanz kennzeichnet.
  - `border.nav-active`: Markierung des aktiven Navigationspunkts (Regel 11).
  - `overlay.scrim`: Abdunklung hinter Dialog und Bottom Sheet.
- Typografie: Inter für Fließtext, Nunito für Überschriften, Navigation und Wortmarke (`typography.family-display`), beide lokal ausgeliefert (Lizenz OFL), ohne Abruf bei Dritten.
- Layoutmaße:
  - `size.text-max` = 576 px: höchste Breite einer Lesespalte für Fließtext, etwa 72 Zeichen.
  - `size.content-max` = 720 px: mittige Inhaltsspalte für Listen, Formulare und Startseite ab `breakpoint.tablet`; darunter volle Breite.
  - `size.control` = 44 px: Höhe von Buttons und Eingabefeldern.
  - `size.bar` = 64 px: Höhe von Kopfzeile und Leiste unten.
  - `size.nav-rail` = 96 px: Breite der Navigationsleiste ab `breakpoint.tablet`.
  - `size.nav-sidebar` = 264 px: Breite der Seitenleiste ab `breakpoint.desktop`.
  - `size.date-tile` = 52 px und `size.date-tile-large` = 68 px: Kantenlänge der Datumskachel in der Terminzeile bzw. bei „Als Nächstes“ und im Termin-Detail.
- Bewegung: `motion.duration-short` (140 ms), `motion.duration-medium` (260 ms), `motion.easing-standard` und `motion.easing-soft` (leichtes Nachschwingen). Übergänge von Bedienelementen und Ansichten nutzen diese Tokens. Dekorative Daueranimationen (etwa schwebende Karten auf der Startseite, Ladeflächen) haben eigene Dauern. Jede Bewegung folgt Regel 10.
- Weitere Tokens: Abstände (`space.*`, 4-px-Raster), Radien, Schatten, Verläufe und Symbolgrößen (`size.icon-sm|md|lg`).
- Symbole: Lucide ([lucide.dev](https://lucide.dev), Lizenz ISC, Linienstil), im Frontend über das npm-Paket `@lucide/svelte` (Svelte-5-Komponenten). Nur einzeln und namentlich importierte Symbole (kein `import * as`, keine Auswahl per Zeichenfolge zur Laufzeit), damit nur sie im Bundle landen. Der Satz ist die einzige Symbolquelle; eigene Zeichen entstehen nur nach Entscheidung des Product Owners. Die Liste der verwendeten Symbole steht in Abschnitt 5.
- Symbolgrößen: `size.icon-sm` = 16 px (Fließtext, Badge, Link), `size.icon-md` = 20 px (Button), `size.icon-lg` = 24 px (Alert, Icon-Button, Navigation, Menüeintrag). Strichstärke fest 2 px, unabhängig von der Größe (`absoluteStrokeWidth`). Andere Größen gibt es nicht.
- Symbolfarbe: Symbole erben die Textfarbe (`currentColor`) und werden über die semantischen Texttokens eingefärbt (`text.primary`, `text.secondary`, `text.brand`, `text.info`, `text.success`, `text.warning`, `text.danger`; auf `brand.primary` `text.on-brand`, auf `bg.accent` `text.on-accent`, auf `bg.staging` `text.on-staging`). Eigene Symbolfarben gibt es nicht. Der Tokentest prüft die Texttokens ohne die Partnertexte `text.on-*` auf jedem Hintergrund außer den eigenen Flächen (Regel 12) mit mindestens 3 : 1 (SC 1.4.11, Regel „icons on backgrounds“; als Text gelten für dieselben Tokens 4,5 : 1); die Partnertexte werden gegen ihre Fläche mit 4,5 : 1 geprüft (Abschnitt 3).
- Layoutstufen: Mobil ist die Basis ab 320 px; `breakpoint.tablet` (768 px) und `breakpoint.desktop` (1280 px) sind Untergrenzen (`min-width`). Sie entsprechen den drei Rahmen der Wireframes (Definition of Ready, Punkt 4) und sind Referenzwerte für Media Queries, keine CSS-Variablen.
- Im Frontend ([ADR-007](../09-entscheidungen/ADR-007-frontend-spa-svelte.md)) werden die Tokens als CSS-Variablen bereitgestellt; der Modus folgt nur dem System (`prefers-color-scheme`), ohne Schalter und ohne gespeicherte Wahl (**entschieden, PO 2026-11-27**). Ein Schalter wäre eine eigene Story.

## 2. Regeln für Farbe und Bedienelemente
1. **Kontrast:** Text mindestens 4,5 : 1 (SC 1.4.3), Bedienelemente und aussagekräftige Grafiken mindestens 3 : 1 (SC 1.4.11), in beiden Modi.
2. **Farbe nie allein:** Zusage, Absage, Ausstehend, Fehler und Warnung tragen zusätzlich Symbol oder Text (SC 1.4.1). Im Dunkelmodus unterscheiden sich die getönten Flächen nicht von `bg.surface`.
3. **Rahmen:** `border.default` ist rein dekorativ. Eingabefelder, Checkbox, Radio, Schalter und Auswahlkacheln nutzen `border.control` (mindestens 3 : 1).
4. **Fokus:** sichtbarer Fokusrahmen in `focus.ring`, mindestens 2 px, nie verdeckt (SC 2.4.11).
5. **Verläufe:** Text auf Verläufen nur, wenn jeder Punkt des Verlaufs 4,5 : 1 gegen die Textfarbe erreicht; sonst Text auf Volltonfläche oder Karte.
6. **Zielgröße:** Bedienelemente mindestens 24 × 24 px oder mit ausreichendem Abstand (SC 2.5.8).
7. *(entfallen, PO 2026-12-14: Der Tokentest mit den Lagerfeuer-Werten findet kein Paar mehr, das knapp an der Grenze liegt. Die Nummer bleibt frei, damit die Verweise auf die Regeln 8 bis 12 stimmen.)*
8. **Symbole:** Ein Symbol ist nie der alleinige Bedeutungsträger (Regel 2). Ein Symbol neben sichtbarem Text ist dekorativ (`aria-hidden="true"`). Ein Bedienelement, das nur ein Symbol zeigt (Icon-Button), hat eine Textbeschriftung (`aria-label` mit Fluent-Schlüssel) und mindestens 24 × 24 px Zielgröße (Regel 6).
9. **Gefahr-Fläche:** Die gefüllte Gefahr-Fläche (Button „Löschen“) nutzt `bg.danger` mit `text.on-brand`, nicht `status.danger`: dunkel erreicht `status.danger` mit dieser Schrift nur etwa 3,7 : 1. `bg.danger` ist hell red 600, dunkel red 500.
10. **Bewegung:** Übergänge und Animationen nur unter `prefers-reduced-motion: no-preference`; ohne diese Einstellung wechseln Ansichten sofort. Keine Information steckt nur in Bewegung.
11. **Aktiver Navigationspunkt nie nur Farbe:** Der aktive Punkt hat zusätzlich zur Farbe eine Fläche in `bg.brand-subtle` mit Rahmen oder Balken in `border.nav-active` (mindestens 3 : 1), fette Schrift und `aria-current="page"`.
12. **Eigene Flächen nur mit Partnertext:** Auf `bg.accent` und `bg.staging` steht nur ihr Partnertext (`text.on-accent`, `text.on-staging`), wie auf `bg.danger` nur `text.on-brand` (Regel 9). Andere Texttokens und Symbolfarben werden dort nicht eingesetzt.

## 3. Prüfung
- **Tokentest** (CI): liest `tokens.json`, löst Aliase auf und prüft alle Text-Hintergrund-Paare (4,5 : 1), Rahmen, Marke, Status und Fokus gegen `bg.surface` und `bg.page` (3 : 1) und alle Verlaufspunkte, beide Modi. Scheitert bei jeder Unterschreitung. Für die Tokens aus Abschnitt 1 gelten zusätzlich:
  - `text.on-accent` auf `bg.accent` und `text.on-staging` auf `bg.staging` (4,5 : 1).
  - `border.nav-active` auf `bg.surface`, `bg.page` und `bg.brand-subtle` (3 : 1).
  - Die Regeln für Text und Symbole auf allen Hintergründen schließen die eigenen Flächen `bg.accent` und `bg.staging` und ihre Partnertexte aus, wie `bg.danger` und `text.on-brand` (Regel 12).
- **axe-core** in den Oberflächentests ([ADR-009](../09-entscheidungen/ADR-009-teststrategie-und-architekturregeln.md), Ebene 6) deckt Verläufe und Nicht-Text-Kontraste nicht zuverlässig ab; der Tokentest schließt diese Lücke.
- **Manuell je Feature:** Durchlauf mit Tastatur und Screenreader ([DoD](../../req42/04-product-backlog/ticket-typen.md)).

## 4. Entwurf neuer Oberflächen
Jede Story mit sichtbarer UI hat einen Wireframe für 320, 768 und 1280 px (Excalidraw, `designs/wireframes/`), der nur Token-Namen und gemeinsame Komponenten nennt (Definition of Ready). Fehlt ein Token, wird es zuerst als Design-System-Task umgesetzt. Fehlt eine Komponente und bringt sie echten Mehrwert, legt der Wireframe-Task sie in den gemeinsamen Komponenten an und verwendet sie; der PR begründet jede neue Komponente und nennt die betrachteten Alternativen.

## 5. Symbole
Lucide-Namen, die Wireframes und Komponenten nutzen. Die Größe richtet sich nach dem Bauteil: dieselben Symbole stehen im Button mit 20 px, im Icon-Button mit 24 px. Neue Symbole kommen nur über ein Design-System-Ticket hinzu, damit diese Liste die einzige Quelle bleibt.

| Verwendung | Lucide-Name | Größe | Farbe |
|---|---|---|---|
| Alert Info | `info` | 24 px | `text.info` |
| Alert Erfolg | `circle-check` | 24 px | `text.success` |
| Alert Warnung | `triangle-alert` | 24 px | `text.warning` |
| Alert Fehler | `circle-x` | 24 px | `text.danger` |
| Schließen (Alert, Dialog, Bottom Sheet) | `x` | 24 px | `text.secondary` |
| Konto-Menü | `circle-user` | 24 px (Icon-Button) | Textfarbe des Icon-Buttons |
| Navigation Konto | `circle-user` | 24 px (Navigation) | `text.secondary`, aktiv `text.brand` |
| Konto-Knopf der Seitenleiste | `chevron-right` | 16 px (Knopf) | `text.secondary` |
| Hinzufügen | `plus` | 20 px (Button) | Textfarbe des Buttons |
| Bestätigen, Speichern | `check` | 20 px (Button) | Textfarbe des Buttons |
| Bearbeiten | `pencil` | 24 px (Icon-Button) | Textfarbe des Icon-Buttons |
| Neu laden | `refresh-cw` | 20 px (Button) | Textfarbe des Buttons |
| Navigation Termine | `calendar` | 24 px (Navigation) | `text.secondary`, aktiv `text.brand` |
| Navigation Teams | `users` | 24 px (Navigation) | `text.secondary`, aktiv `text.brand` |
| Navigation Mehr (erst ab mehr als vier Bereichen) | `ellipsis` | 24 px (Navigation) | `text.secondary`, aktiv `text.brand` |
| Abmelden (Menüeintrag) | `log-out` | 24 px (Menüeintrag) | `text.brand` |
| Weiter zu einer Liste oder Seite (Link) | `chevron-right` | 16 px (Link) | Textfarbe des Links |
| Weiter (Button, etwa „Anmelden“) | `arrow-right` | 20 px (Button) | Textfarbe des Buttons |
| Hervorhebung „Als Nächstes“ | `calendar` | 24 px | `text.on-accent` auf `bg.accent` |
| Leere Teamliste | `users` | 24 px | `text.on-accent` auf `bg.accent` |
| Löschen | `trash-2` | 24 px (Icon-Button) | Textfarbe des Icon-Buttons |
| Unter-Teams einklappen (Baum aufgeklappt) | `chevron-down` | 24 px (Knopf 24 × 24 px) | `text.secondary` |
| Unter-Teams ausklappen (Baum eingeklappt) | `chevron-right` | 24 px (Knopf 24 × 24 px) | `text.secondary` |
| Termin anlegen | `calendar-plus` | 20 px (Button), 24 px (Icon-Button) | Textfarbe des (Icon-)Buttons |
| Zurück zur Liste (Rücklink) | `chevron-left` | 16 px (Link) | Textfarbe des Links |
| Zeit eines Termins | `clock` | 16 px (Fließtext) | `text.secondary` |
| Ort eines Termins | `map-pin` | 16 px (Fließtext) | `text.secondary` |
| Team eines Termins („Als Nächstes“) | `users` | 16 px (Fließtext) | `text.secondary` |
| Termin abgesagt (Badge) | `ban` | 16 px (Badge) | Textfarbe des Badges |

## Risiken
- Knappe Werte: knappster Wert ist `border.success` auf `bg.page` (hell) mit 3,13 : 1; jede Änderung der Flächen- oder Grauwerte erneut prüfen (der Tokentest tut das).
- Das Aussehen im Dunkelmodus (hellere Primärfläche mit dunkler Schrift) ist eine Gestaltungsentscheidung des Product Owners (getroffen 2026-11-24).
