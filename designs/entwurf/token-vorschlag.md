# Token-Vorschlag zum Designentwurf

Entwurf, nicht freigegeben. `designs/tokens/tokens.json` bleibt unverändert; jede Richtung legt in `richtung-*/tokens.json` nur Änderungen und Ergänzungen ab (gleiches Format, W3C-DTCG). Der Product Owner hat am 2026-12-13 Richtung A gewählt; ihr Teil wird in Task #221 nach `designs/tokens/tokens.json` übernommen.

## Neu berechnen

```sh
node designs/entwurf/tools/tokens.mjs          # schreibt richtung-*/tokens/tokens.css, $extensions in richtung-*/tokens.json und die Tabellen unten
node designs/entwurf/tools/tokens.mjs --check  # schreibt nichts; scheitert bei Unterschreitung oder veralteten Dateien
```

Das Skript führt Basis und Richtung zusammen (Richtung gewinnt), löst Aliase auf und misst nach den Regeln des Tokentests (`frontend/app/src/lib/tokens/contrast.test.ts`): Text 4,5 : 1 auf jedem `bg.*`, Symbolfarben 3 : 1 auf jedem `bg.*`, `text.on-brand` auf `brand.primary` und `bg.danger`, Bedienelemente, Marke, Status und Fokus 3 : 1 gegen `bg.surface` und `bg.page`, Fokus und `border.control` auf `bg.muted` und `bg.brand-subtle`, weiße Schrift an jedem Prozentpunkt der Verläufe `gradient.brand` und `gradient.landing`. Jeder semantische Farbtoken braucht eine Regel (Ausnahme wie bisher `border.default`, rein dekorativ). „knapp“ heißt weniger als 0,15 über der Grenze, wie im Tokentest.

Die Werte stehen zusätzlich maschinenlesbar in `richtung-*/tokens.json` unter `$extensions["chronos.kontrast"]`.

## Ergänzungen in beiden Richtungen

| Token | Wert | Begründung |
|---|---|---|
| `size.content-max` | 720 px | Mittige Inhaltsspalte für Listen, Formulare und die Startseite. `size.text-max` (576 px, etwa 72 Zeichen) bleibt die Grenze für Fließtext. 720 = 576 px Lesespalte + 2 × `space.8` Innenabstand einer Karte + Platz für eine Zeilenaktion (44 px Ziel + `space.4`); zwei Kacheln passen nebeneinander, ohne dass Namen mit 32 Zeichen umbrechen. Bei 1280 px bleibt neben Seitenleiste (A) oder ohne sie (B) ein ruhiger Rand, die Spalte steht mittig. |
| `size.bar` | 64 px | Höhe von Kopfzeile und Leiste unten. 48 px (bisher `space.12`) lässt neben Symbol und Beschriftung keinen Luftraum. |
| `size.control` | 44 px | Höhe von Buttons und Feldern; deutlich über dem Mindestziel von 24 px (K-012 Regel 6) und angenehm für Daumen. Bisher 40 px ohne Token (S105). |
| `radius.xl` | A 20 px, B 16 px | Karten, Dialoge, Navigationsflächen. Prägt die Form der Richtung. |
| `motion.duration-short`, `motion.duration-medium`, `motion.easing-standard` | 120 bis 260 ms | Bewegung war bisher ohne Token. Jede Bewegung steht unter `@media (prefers-reduced-motion: no-preference)`; ohne diese Einstellung wechseln Ansichten ohne Übergang. |
| `bg.accent`, `text.on-accent` | A Aprikose, B Safran | Warme Hervorhebung („Als Nächstes“, Zähler, aktive Markierung in B). Text darauf nur `text.on-accent`. |
| `bg.staging`, `text.on-staging` | Aprikose bzw. Safran mit dunkler Schrift | Band „Staging“ über dem Logo. Text mindestens 4,5 : 1 in beiden Modi. |
| `border.nav-active` | Markenfarbe | Markierung des aktiven Navigationspunkts. Sie ist nie allein: Der aktive Punkt hat zusätzlich eine Fläche, fette Schrift und `aria-current="page"`. |
| `overlay.scrim` | Glutschwarz bzw. Nachtviolett mit 55 bis 60 % Deckkraft | Abdunklung hinter Dialog und Bottom Sheet (fehlte laut S105). |
| `text.success`, `text.warning` (hell) | green 800, amber 800 | Die wärmeren und etwas dunkleren `bg.muted` beider Richtungen drücken green 700 und amber 700 auf 4,2 bis 4,4 : 1; eine Stufe dunkler hält alle Paare über 4,7 : 1. |
| `typography.style.nav`, `typography.style.nav-compact` | 16 bzw. 15 px; 12 px | Navigationspunkte und Beschriftungen unter Symbolen. |
| `typography.style.display-compact` | A 40/48, B 44/48 | Display unter 768 px, damit „Chronos“ bei 320 px nicht umbricht. |
| `typography.weight.*` (medium, semibold, bold, extrabold) | 500 bis 800 | Gewichte für Hervorhebungen außerhalb der Textstile (aktiver Navigationspunkt, Beschriftungen, Buttons). |
| `typography.tracking.caps`, `typography.tracking.band` | 0,08 em; 0,12 em | Zeichenabstand für Beschriftungen in Großbuchstaben und im Staging-Band. |

## Richtung A „Lagerfeuer“

- **Neue Primitives:** `sand` (warme Neutraltöne hell, mit eigener Stufe 600), `ember` (warme Neutraltöne dunkel), `apricot`, `plum` (dunkle Markenflächen), `rose` (nur im dekorativen Verlauf), `green.800`, `amber.800`.
- **Geändert hell:** `bg.page` Sandweiß statt Grau 50, `bg.muted` Sand 100, `border.default`/`border.control` sandfarben, Text in warmem Dunkelbraun statt Blaugrau, abgestuft wie in der Basis (primary sand 900, secondary 700, muted 600). Marke bleibt purple 600 (Wiedererkennung, 5,38 : 1 mit Weiß).
- **Geändert dunkel:** Glutschwarz statt Neutralgrau (`ember.900/800/750`), Text in warmem Weiß. Marke bleibt purple 400 mit dunkler Schrift.
- **Typografie:** `typography.family-display` = Nunito (rund, freundlich, OFL) für Überschriften, Navigation und Wortmarke; Fließtext bleibt Inter. Überschriften etwas größer (H1 32/40, ExtraBold). Abweichung von K-012 („Typografie (Inter)“), siehe Vorschlag im Wiki.
- **Form und Tiefe:** `radius.2xl` 28 px (Bottom Sheet, Bühnen der Startseite), `shadow.glow` (weich, warm getönt), `gradient.glow` (Violett → Rosé → Aprikose, nur dekorativ, nie Text darauf), `motion.easing-soft` mit leichtem Nachschwingen.
- **Layout:** `size.nav-sidebar` 264 px (ab 1280 px), `size.nav-rail` 96 px (ab 768 px).
- **Ausblick Termine** (nicht Teil von Ticket 210): `size.wide-max` 1040 px für zweispaltige Ansichten wie das Termin-Detail ab 1280 px, `size.date-tile` 52 px und `size.date-tile-large` 68 px für die Datumskachel. Keine neuen Farben: Antworten nutzen die vorhandenen Status-Tokens (`text.success`, `text.warning`, `text.danger` mit den `*-subtle`-Flächen), „Antwort offen“ nutzt `bg.accent`.

## Richtung B „Kompass“

- **Neue Primitives:** `stone` (warmes Steingrau hell, mit eigener Stufe 600), `night` (violettstichiges Dunkel), `ink` (tiefes Tintenviolett), `saffron`, `green.800`, `amber.800`.
- **Geändert hell:** `bg.page` Stein 50, Marke von purple 600 zu Tintenviolett `ink.700` (8,98 : 1 mit Weiß), `text.brand` und `border.brand` ebenso, `focus.ring` `ink.600`, Text in Steingrau abgestuft wie in der Basis (primary stone 900, secondary 700, muted 600).
- **Geändert dunkel:** Nachtviolett statt Neutralgrau, Marke `ink.400` mit dunkler Schrift.
- **Neu:** `bg.inverse` (tiefe Farbfläche für Kopfleiste und Startbühne) mit `text.on-inverse` und `focus.on-inverse` (Safran, weil der violette Fokusring auf der dunklen Fläche nicht 3 : 1 erreicht); `bg.accent` dient auf `bg.inverse` als Markierung des aktiven Punkts (Regel „indicator and focus on inverse“, 3 : 1).
- **Typografie:** nur Inter, kräftiger (Display 56/60 ExtraBold, H1 32/38 ExtraBold, enger Zeichenabstand), dazu `typography.style.overline` für Abschnittsmarken. Keine neue Schrift.
- **Form und Tiefe:** `radius.sm` 6 px und `radius.xl` 16 px, klare Kanten, `shadow.dock` nur für das schwebende Dock.
- **Layout:** `size.page-max` 1120 px für Kopfleiste und Startbühne ab 1280 px.

## Erweiterung des Tokentests

Wird eine Richtung übernommen, braucht `contrast.test.ts` diese Regeln zusätzlich (im Skript `EXTRA_RULES`):

- `text.on-accent` auf `bg.accent`, `text.on-staging` auf `bg.staging`, `text.on-inverse` auf `bg.inverse` (je 4,5 : 1).
- `bg.accent` und `focus.on-inverse` auf `bg.inverse` (3 : 1, nur B).
- `border.nav-active` auf `bg.surface`, `bg.page` und `bg.brand-subtle` (3 : 1).
- Die Regel „text on backgrounds“ und „icons on backgrounds“ schließen die neuen eigenen Flächen (`bg.accent`, `bg.inverse`, `bg.staging`) und ihre Partnertexte aus, so wie heute `bg.danger` und `text.on-brand`.

## Kontrastwerte Richtung A

274 Paare, keine Unterschreitung. Kleinster Textwert 4,76 : 1, kleinster Nicht-Text-Wert 3,13 : 1 (`border.success` auf `bg.page`, hell; unverändert aus der Basis).

<!-- kontrast-richtung-a:start -->
| Modus | Regel | Vordergrund | Hintergrund | Kontrast | Grenze | Ergebnis |
|---|---|---|---|---|---|---|
| light | text on backgrounds | `text.primary` | `bg.page` | 15,27 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.primary` | `bg.surface` | 16,07 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.primary` | `bg.muted` | 14,20 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.primary` | `bg.brand-subtle` | 14,46 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.primary` | `bg.success-subtle` | 15,35 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.primary` | `bg.danger-subtle` | 14,69 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.primary` | `bg.warning-subtle` | 15,54 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.secondary` | `bg.page` | 8,30 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.secondary` | `bg.surface` | 8,74 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.secondary` | `bg.muted` | 7,72 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.secondary` | `bg.brand-subtle` | 7,86 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.secondary` | `bg.success-subtle` | 8,35 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.secondary` | `bg.danger-subtle` | 7,99 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.secondary` | `bg.warning-subtle` | 8,45 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.muted` | `bg.page` | 6,33 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.muted` | `bg.surface` | 6,66 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.muted` | `bg.muted` | 5,89 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.muted` | `bg.brand-subtle` | 6,00 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.muted` | `bg.success-subtle` | 6,36 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.muted` | `bg.danger-subtle` | 6,09 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.muted` | `bg.warning-subtle` | 6,44 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.brand` | `bg.page` | 5,11 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.brand` | `bg.surface` | 5,38 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.brand` | `bg.muted` | 4,76 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.brand` | `bg.brand-subtle` | 4,84 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.brand` | `bg.success-subtle` | 5,14 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.brand` | `bg.danger-subtle` | 4,92 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.brand` | `bg.warning-subtle` | 5,20 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.success` | `bg.page` | 6,77 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.success` | `bg.surface` | 7,13 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.success` | `bg.muted` | 6,30 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.success` | `bg.brand-subtle` | 6,42 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.success` | `bg.success-subtle` | 6,81 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.success` | `bg.danger-subtle` | 6,52 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.success` | `bg.warning-subtle` | 6,89 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.danger` | `bg.page` | 6,15 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.danger` | `bg.surface` | 6,47 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.danger` | `bg.muted` | 5,72 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.danger` | `bg.brand-subtle` | 5,82 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.danger` | `bg.success-subtle` | 6,18 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.danger` | `bg.danger-subtle` | 5,91 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.danger` | `bg.warning-subtle` | 6,26 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.warning` | `bg.page` | 6,74 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.warning` | `bg.surface` | 7,09 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.warning` | `bg.muted` | 6,27 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.warning` | `bg.brand-subtle` | 6,38 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.warning` | `bg.success-subtle` | 6,77 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.warning` | `bg.danger-subtle` | 6,48 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.warning` | `bg.warning-subtle` | 6,85 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.info` | `bg.page` | 6,37 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.info` | `bg.surface` | 6,70 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.info` | `bg.muted` | 5,92 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.info` | `bg.brand-subtle` | 6,03 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.info` | `bg.success-subtle` | 6,40 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.info` | `bg.danger-subtle` | 6,13 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.info` | `bg.warning-subtle` | 6,48 : 1 | 4,50 : 1 | ok |
| light | text on brand | `text.on-brand` | `brand.primary` | 5,38 : 1 | 4,50 : 1 | ok |
| light | text on brand | `text.on-brand` | `bg.danger` | 4,83 : 1 | 4,50 : 1 | ok |
| light | non-text on surface and page | `brand.primary` | `bg.surface` | 5,38 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `brand.primary` | `bg.page` | 5,11 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `bg.danger` | `bg.surface` | 4,83 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `bg.danger` | `bg.page` | 4,59 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `status.success` | `bg.surface` | 5,02 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `status.success` | `bg.page` | 4,76 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `status.danger` | `bg.surface` | 4,83 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `status.danger` | `bg.page` | 4,59 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `status.warning` | `bg.surface` | 5,02 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `status.warning` | `bg.page` | 4,77 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `focus.ring` | `bg.surface` | 5,38 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `focus.ring` | `bg.page` | 5,11 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `border.control` | `bg.surface` | 4,47 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `border.control` | `bg.page` | 4,24 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `border.brand` | `bg.surface` | 5,38 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `border.brand` | `bg.page` | 5,11 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `border.success` | `bg.surface` | 3,30 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `border.success` | `bg.page` | 3,13 : 1 | 3,00 : 1 | knapp |
| light | non-text on surface and page | `border.danger` | `bg.surface` | 4,83 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `border.danger` | `bg.page` | 4,59 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.primary` | `bg.page` | 15,27 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.primary` | `bg.surface` | 16,07 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.primary` | `bg.muted` | 14,20 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.primary` | `bg.brand-subtle` | 14,46 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.primary` | `bg.success-subtle` | 15,35 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.primary` | `bg.danger-subtle` | 14,69 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.primary` | `bg.warning-subtle` | 15,54 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.secondary` | `bg.page` | 8,30 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.secondary` | `bg.surface` | 8,74 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.secondary` | `bg.muted` | 7,72 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.secondary` | `bg.brand-subtle` | 7,86 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.secondary` | `bg.success-subtle` | 8,35 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.secondary` | `bg.danger-subtle` | 7,99 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.secondary` | `bg.warning-subtle` | 8,45 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.brand` | `bg.page` | 5,11 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.brand` | `bg.surface` | 5,38 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.brand` | `bg.muted` | 4,76 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.brand` | `bg.brand-subtle` | 4,84 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.brand` | `bg.success-subtle` | 5,14 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.brand` | `bg.danger-subtle` | 4,92 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.brand` | `bg.warning-subtle` | 5,20 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.info` | `bg.page` | 6,37 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.info` | `bg.surface` | 6,70 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.info` | `bg.muted` | 5,92 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.info` | `bg.brand-subtle` | 6,03 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.info` | `bg.success-subtle` | 6,40 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.info` | `bg.danger-subtle` | 6,13 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.info` | `bg.warning-subtle` | 6,48 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.success` | `bg.page` | 6,77 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.success` | `bg.surface` | 7,13 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.success` | `bg.muted` | 6,30 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.success` | `bg.brand-subtle` | 6,42 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.success` | `bg.success-subtle` | 6,81 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.success` | `bg.danger-subtle` | 6,52 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.success` | `bg.warning-subtle` | 6,89 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.warning` | `bg.page` | 6,74 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.warning` | `bg.surface` | 7,09 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.warning` | `bg.muted` | 6,27 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.warning` | `bg.brand-subtle` | 6,38 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.warning` | `bg.success-subtle` | 6,77 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.warning` | `bg.danger-subtle` | 6,48 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.warning` | `bg.warning-subtle` | 6,85 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.danger` | `bg.page` | 6,15 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.danger` | `bg.surface` | 6,47 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.danger` | `bg.muted` | 5,72 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.danger` | `bg.brand-subtle` | 5,82 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.danger` | `bg.success-subtle` | 6,18 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.danger` | `bg.danger-subtle` | 5,91 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.danger` | `bg.warning-subtle` | 6,26 : 1 | 3,00 : 1 | ok |
| light | focus ring and control border on muted and brand-subtle | `focus.ring` | `bg.muted` | 4,76 : 1 | 3,00 : 1 | ok |
| light | focus ring and control border on muted and brand-subtle | `focus.ring` | `bg.brand-subtle` | 4,84 : 1 | 3,00 : 1 | ok |
| light | focus ring and control border on muted and brand-subtle | `border.control` | `bg.muted` | 3,95 : 1 | 3,00 : 1 | ok |
| light | focus ring and control border on muted and brand-subtle | `border.control` | `bg.brand-subtle` | 4,02 : 1 | 3,00 : 1 | ok |
| light | text on accent | `text.on-accent` | `bg.accent` | 11,69 : 1 | 4,50 : 1 | ok |
| light | text on staging | `text.on-staging` | `bg.staging` | 9,50 : 1 | 4,50 : 1 | ok |
| light | navigation indicator on surface and page | `border.nav-active` | `bg.surface` | 5,38 : 1 | 3,00 : 1 | ok |
| light | navigation indicator on surface and page | `border.nav-active` | `bg.page` | 5,11 : 1 | 3,00 : 1 | ok |
| light | navigation indicator on surface and page | `border.nav-active` | `bg.brand-subtle` | 4,84 : 1 | 3,00 : 1 | ok |
| dark | text on backgrounds | `text.primary` | `bg.page` | 17,06 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.primary` | `bg.surface` | 15,46 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.primary` | `bg.muted` | 13,18 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.primary` | `bg.brand-subtle` | 13,08 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.primary` | `bg.success-subtle` | 15,46 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.primary` | `bg.danger-subtle` | 15,46 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.primary` | `bg.warning-subtle` | 15,46 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.secondary` | `bg.page` | 13,98 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.secondary` | `bg.surface` | 12,67 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.secondary` | `bg.muted` | 10,80 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.secondary` | `bg.brand-subtle` | 10,72 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.secondary` | `bg.success-subtle` | 12,67 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.secondary` | `bg.danger-subtle` | 12,67 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.secondary` | `bg.warning-subtle` | 12,67 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.muted` | `bg.page` | 10,68 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.muted` | `bg.surface` | 9,68 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.muted` | `bg.muted` | 8,25 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.muted` | `bg.brand-subtle` | 8,19 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.muted` | `bg.success-subtle` | 9,68 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.muted` | `bg.danger-subtle` | 9,68 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.muted` | `bg.warning-subtle` | 9,68 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.brand` | `bg.page` | 10,32 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.brand` | `bg.surface` | 9,35 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.brand` | `bg.muted` | 7,97 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.brand` | `bg.brand-subtle` | 7,91 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.brand` | `bg.success-subtle` | 9,35 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.brand` | `bg.danger-subtle` | 9,35 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.brand` | `bg.warning-subtle` | 9,35 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.success` | `bg.page` | 8,00 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.success` | `bg.surface` | 7,25 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.success` | `bg.muted` | 6,18 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.success` | `bg.brand-subtle` | 6,13 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.success` | `bg.success-subtle` | 7,25 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.success` | `bg.danger-subtle` | 7,25 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.success` | `bg.warning-subtle` | 7,25 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.danger` | `bg.page` | 9,61 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.danger` | `bg.surface` | 8,71 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.danger` | `bg.muted` | 7,42 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.danger` | `bg.brand-subtle` | 7,36 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.danger` | `bg.success-subtle` | 8,71 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.danger` | `bg.danger-subtle` | 8,71 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.danger` | `bg.warning-subtle` | 8,71 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.warning` | `bg.page` | 10,92 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.warning` | `bg.surface` | 9,90 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.warning` | `bg.muted` | 8,44 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.warning` | `bg.brand-subtle` | 8,37 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.warning` | `bg.success-subtle` | 9,90 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.warning` | `bg.danger-subtle` | 9,90 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.warning` | `bg.warning-subtle` | 9,90 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.info` | `bg.page` | 10,11 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.info` | `bg.surface` | 9,17 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.info` | `bg.muted` | 7,81 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.info` | `bg.brand-subtle` | 7,75 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.info` | `bg.success-subtle` | 9,17 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.info` | `bg.danger-subtle` | 9,17 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.info` | `bg.warning-subtle` | 9,17 : 1 | 4,50 : 1 | ok |
| dark | text on brand | `text.on-brand` | `brand.primary` | 6,90 : 1 | 4,50 : 1 | ok |
| dark | text on brand | `text.on-brand` | `bg.danger` | 4,85 : 1 | 4,50 : 1 | ok |
| dark | non-text on surface and page | `brand.primary` | `bg.surface` | 6,26 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `brand.primary` | `bg.page` | 6,90 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `bg.danger` | `bg.surface` | 4,39 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `bg.danger` | `bg.page` | 4,85 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `status.success` | `bg.surface` | 3,30 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `status.success` | `bg.page` | 3,64 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `status.danger` | `bg.surface` | 3,42 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `status.danger` | `bg.page` | 3,78 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `status.warning` | `bg.surface` | 3,29 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `status.warning` | `bg.page` | 3,63 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `focus.ring` | `bg.surface` | 6,26 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `focus.ring` | `bg.page` | 6,90 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `border.control` | `bg.surface` | 5,09 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `border.control` | `bg.page` | 5,61 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `border.brand` | `bg.surface` | 6,26 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `border.brand` | `bg.page` | 6,90 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `border.success` | `bg.surface` | 7,25 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `border.success` | `bg.page` | 8,00 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `border.danger` | `bg.surface` | 4,39 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `border.danger` | `bg.page` | 4,85 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.primary` | `bg.page` | 17,06 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.primary` | `bg.surface` | 15,46 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.primary` | `bg.muted` | 13,18 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.primary` | `bg.brand-subtle` | 13,08 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.primary` | `bg.success-subtle` | 15,46 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.primary` | `bg.danger-subtle` | 15,46 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.primary` | `bg.warning-subtle` | 15,46 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.secondary` | `bg.page` | 13,98 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.secondary` | `bg.surface` | 12,67 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.secondary` | `bg.muted` | 10,80 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.secondary` | `bg.brand-subtle` | 10,72 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.secondary` | `bg.success-subtle` | 12,67 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.secondary` | `bg.danger-subtle` | 12,67 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.secondary` | `bg.warning-subtle` | 12,67 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.brand` | `bg.page` | 10,32 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.brand` | `bg.surface` | 9,35 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.brand` | `bg.muted` | 7,97 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.brand` | `bg.brand-subtle` | 7,91 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.brand` | `bg.success-subtle` | 9,35 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.brand` | `bg.danger-subtle` | 9,35 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.brand` | `bg.warning-subtle` | 9,35 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.info` | `bg.page` | 10,11 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.info` | `bg.surface` | 9,17 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.info` | `bg.muted` | 7,81 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.info` | `bg.brand-subtle` | 7,75 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.info` | `bg.success-subtle` | 9,17 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.info` | `bg.danger-subtle` | 9,17 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.info` | `bg.warning-subtle` | 9,17 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.success` | `bg.page` | 8,00 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.success` | `bg.surface` | 7,25 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.success` | `bg.muted` | 6,18 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.success` | `bg.brand-subtle` | 6,13 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.success` | `bg.success-subtle` | 7,25 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.success` | `bg.danger-subtle` | 7,25 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.success` | `bg.warning-subtle` | 7,25 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.warning` | `bg.page` | 10,92 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.warning` | `bg.surface` | 9,90 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.warning` | `bg.muted` | 8,44 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.warning` | `bg.brand-subtle` | 8,37 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.warning` | `bg.success-subtle` | 9,90 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.warning` | `bg.danger-subtle` | 9,90 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.warning` | `bg.warning-subtle` | 9,90 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.danger` | `bg.page` | 9,61 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.danger` | `bg.surface` | 8,71 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.danger` | `bg.muted` | 7,42 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.danger` | `bg.brand-subtle` | 7,36 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.danger` | `bg.success-subtle` | 8,71 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.danger` | `bg.danger-subtle` | 8,71 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.danger` | `bg.warning-subtle` | 8,71 : 1 | 3,00 : 1 | ok |
| dark | focus ring and control border on muted and brand-subtle | `focus.ring` | `bg.muted` | 5,33 : 1 | 3,00 : 1 | ok |
| dark | focus ring and control border on muted and brand-subtle | `focus.ring` | `bg.brand-subtle` | 5,29 : 1 | 3,00 : 1 | ok |
| dark | focus ring and control border on muted and brand-subtle | `border.control` | `bg.muted` | 4,34 : 1 | 3,00 : 1 | ok |
| dark | focus ring and control border on muted and brand-subtle | `border.control` | `bg.brand-subtle` | 4,30 : 1 | 3,00 : 1 | ok |
| dark | text on accent | `text.on-accent` | `bg.accent` | 10,78 : 1 | 4,50 : 1 | ok |
| dark | text on staging | `text.on-staging` | `bg.staging` | 10,78 : 1 | 4,50 : 1 | ok |
| dark | navigation indicator on surface and page | `border.nav-active` | `bg.surface` | 9,35 : 1 | 3,00 : 1 | ok |
| dark | navigation indicator on surface and page | `border.nav-active` | `bg.page` | 10,32 : 1 | 3,00 : 1 | ok |
| dark | navigation indicator on surface and page | `border.nav-active` | `bg.brand-subtle` | 7,91 : 1 | 3,00 : 1 | ok |
| beide | gradient with white text | `primitive.white` | `gradient.brand` | 5,38 : 1 | 4,50 : 1 | ok |
| beide | gradient with white text | `primitive.white` | `gradient.landing` | 5,18 : 1 | 4,50 : 1 | ok |
<!-- kontrast-richtung-a:end -->

## Kontrastwerte Richtung B

280 Paare, keine Unterschreitung. Kleinster Textwert 4,83 : 1, kleinster Nicht-Text-Wert 3,03 : 1 (`border.success` auf `bg.page`, hell; unverändert aus der Basis, knapp wegen des wärmeren Seitengrunds).

<!-- kontrast-richtung-b:start -->
| Modus | Regel | Vordergrund | Hintergrund | Kontrast | Grenze | Ergebnis |
|---|---|---|---|---|---|---|
| light | text on backgrounds | `text.primary` | `bg.page` | 16,21 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.primary` | `bg.surface` | 17,63 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.primary` | `bg.muted` | 14,85 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.primary` | `bg.brand-subtle` | 15,52 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.primary` | `bg.success-subtle` | 16,85 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.primary` | `bg.danger-subtle` | 16,12 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.primary` | `bg.warning-subtle` | 17,05 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.secondary` | `bg.page` | 9,63 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.secondary` | `bg.surface` | 10,48 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.secondary` | `bg.muted` | 8,82 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.secondary` | `bg.brand-subtle` | 9,22 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.secondary` | `bg.success-subtle` | 10,01 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.secondary` | `bg.danger-subtle` | 9,58 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.secondary` | `bg.warning-subtle` | 10,13 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.muted` | `bg.page` | 6,91 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.muted` | `bg.surface` | 7,52 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.muted` | `bg.muted` | 6,33 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.muted` | `bg.brand-subtle` | 6,62 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.muted` | `bg.success-subtle` | 7,18 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.muted` | `bg.danger-subtle` | 6,87 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.muted` | `bg.warning-subtle` | 7,27 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.brand` | `bg.page` | 8,25 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.brand` | `bg.surface` | 8,98 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.brand` | `bg.muted` | 7,56 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.brand` | `bg.brand-subtle` | 7,91 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.brand` | `bg.success-subtle` | 8,58 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.brand` | `bg.danger-subtle` | 8,21 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.brand` | `bg.warning-subtle` | 8,68 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.success` | `bg.page` | 6,55 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.success` | `bg.surface` | 7,13 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.success` | `bg.muted` | 6,00 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.success` | `bg.brand-subtle` | 6,28 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.success` | `bg.success-subtle` | 6,81 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.success` | `bg.danger-subtle` | 6,52 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.success` | `bg.warning-subtle` | 6,89 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.danger` | `bg.page` | 5,95 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.danger` | `bg.surface` | 6,47 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.danger` | `bg.muted` | 5,45 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.danger` | `bg.brand-subtle` | 5,70 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.danger` | `bg.success-subtle` | 6,18 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.danger` | `bg.danger-subtle` | 5,91 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.danger` | `bg.warning-subtle` | 6,26 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.warning` | `bg.page` | 6,52 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.warning` | `bg.surface` | 7,09 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.warning` | `bg.muted` | 5,97 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.warning` | `bg.brand-subtle` | 6,24 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.warning` | `bg.success-subtle` | 6,77 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.warning` | `bg.danger-subtle` | 6,48 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.warning` | `bg.warning-subtle` | 6,85 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.info` | `bg.page` | 6,16 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.info` | `bg.surface` | 6,70 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.info` | `bg.muted` | 5,64 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.info` | `bg.brand-subtle` | 5,90 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.info` | `bg.success-subtle` | 6,40 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.info` | `bg.danger-subtle` | 6,13 : 1 | 4,50 : 1 | ok |
| light | text on backgrounds | `text.info` | `bg.warning-subtle` | 6,48 : 1 | 4,50 : 1 | ok |
| light | text on brand | `text.on-brand` | `brand.primary` | 8,98 : 1 | 4,50 : 1 | ok |
| light | text on brand | `text.on-brand` | `bg.danger` | 4,83 : 1 | 4,50 : 1 | ok |
| light | non-text on surface and page | `brand.primary` | `bg.surface` | 8,98 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `brand.primary` | `bg.page` | 8,25 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `bg.danger` | `bg.surface` | 4,83 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `bg.danger` | `bg.page` | 4,44 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `status.success` | `bg.surface` | 5,02 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `status.success` | `bg.page` | 4,61 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `status.danger` | `bg.surface` | 4,83 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `status.danger` | `bg.page` | 4,44 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `status.warning` | `bg.surface` | 5,02 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `status.warning` | `bg.page` | 4,61 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `focus.ring` | `bg.surface` | 7,10 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `focus.ring` | `bg.page` | 6,53 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `border.control` | `bg.surface` | 5,13 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `border.control` | `bg.page` | 4,72 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `border.brand` | `bg.surface` | 8,98 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `border.brand` | `bg.page` | 8,25 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `border.success` | `bg.surface` | 3,30 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `border.success` | `bg.page` | 3,03 : 1 | 3,00 : 1 | knapp |
| light | non-text on surface and page | `border.danger` | `bg.surface` | 4,83 : 1 | 3,00 : 1 | ok |
| light | non-text on surface and page | `border.danger` | `bg.page` | 4,44 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.primary` | `bg.page` | 16,21 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.primary` | `bg.surface` | 17,63 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.primary` | `bg.muted` | 14,85 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.primary` | `bg.brand-subtle` | 15,52 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.primary` | `bg.success-subtle` | 16,85 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.primary` | `bg.danger-subtle` | 16,12 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.primary` | `bg.warning-subtle` | 17,05 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.secondary` | `bg.page` | 9,63 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.secondary` | `bg.surface` | 10,48 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.secondary` | `bg.muted` | 8,82 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.secondary` | `bg.brand-subtle` | 9,22 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.secondary` | `bg.success-subtle` | 10,01 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.secondary` | `bg.danger-subtle` | 9,58 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.secondary` | `bg.warning-subtle` | 10,13 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.brand` | `bg.page` | 8,25 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.brand` | `bg.surface` | 8,98 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.brand` | `bg.muted` | 7,56 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.brand` | `bg.brand-subtle` | 7,91 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.brand` | `bg.success-subtle` | 8,58 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.brand` | `bg.danger-subtle` | 8,21 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.brand` | `bg.warning-subtle` | 8,68 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.info` | `bg.page` | 6,16 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.info` | `bg.surface` | 6,70 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.info` | `bg.muted` | 5,64 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.info` | `bg.brand-subtle` | 5,90 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.info` | `bg.success-subtle` | 6,40 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.info` | `bg.danger-subtle` | 6,13 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.info` | `bg.warning-subtle` | 6,48 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.success` | `bg.page` | 6,55 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.success` | `bg.surface` | 7,13 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.success` | `bg.muted` | 6,00 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.success` | `bg.brand-subtle` | 6,28 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.success` | `bg.success-subtle` | 6,81 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.success` | `bg.danger-subtle` | 6,52 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.success` | `bg.warning-subtle` | 6,89 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.warning` | `bg.page` | 6,52 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.warning` | `bg.surface` | 7,09 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.warning` | `bg.muted` | 5,97 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.warning` | `bg.brand-subtle` | 6,24 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.warning` | `bg.success-subtle` | 6,77 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.warning` | `bg.danger-subtle` | 6,48 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.warning` | `bg.warning-subtle` | 6,85 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.danger` | `bg.page` | 5,95 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.danger` | `bg.surface` | 6,47 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.danger` | `bg.muted` | 5,45 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.danger` | `bg.brand-subtle` | 5,70 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.danger` | `bg.success-subtle` | 6,18 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.danger` | `bg.danger-subtle` | 5,91 : 1 | 3,00 : 1 | ok |
| light | icons on backgrounds | `text.danger` | `bg.warning-subtle` | 6,26 : 1 | 3,00 : 1 | ok |
| light | focus ring and control border on muted and brand-subtle | `focus.ring` | `bg.muted` | 5,98 : 1 | 3,00 : 1 | ok |
| light | focus ring and control border on muted and brand-subtle | `focus.ring` | `bg.brand-subtle` | 6,25 : 1 | 3,00 : 1 | ok |
| light | focus ring and control border on muted and brand-subtle | `border.control` | `bg.muted` | 4,32 : 1 | 3,00 : 1 | ok |
| light | focus ring and control border on muted and brand-subtle | `border.control` | `bg.brand-subtle` | 4,52 : 1 | 3,00 : 1 | ok |
| light | text on accent | `text.on-accent` | `bg.accent` | 10,64 : 1 | 4,50 : 1 | ok |
| light | text on inverse | `text.on-inverse` | `bg.inverse` | 15,89 : 1 | 4,50 : 1 | ok |
| light | text on staging | `text.on-staging` | `bg.staging` | 10,64 : 1 | 4,50 : 1 | ok |
| light | indicator and focus on inverse | `bg.accent` | `bg.inverse` | 9,52 : 1 | 3,00 : 1 | ok |
| light | indicator and focus on inverse | `focus.on-inverse` | `bg.inverse` | 9,52 : 1 | 3,00 : 1 | ok |
| light | navigation indicator on surface and page | `border.nav-active` | `bg.surface` | 8,98 : 1 | 3,00 : 1 | ok |
| light | navigation indicator on surface and page | `border.nav-active` | `bg.page` | 8,25 : 1 | 3,00 : 1 | ok |
| light | navigation indicator on surface and page | `border.nav-active` | `bg.brand-subtle` | 7,91 : 1 | 3,00 : 1 | ok |
| dark | text on backgrounds | `text.primary` | `bg.page` | 17,06 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.primary` | `bg.surface` | 15,57 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.primary` | `bg.muted` | 13,38 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.primary` | `bg.brand-subtle` | 14,56 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.primary` | `bg.success-subtle` | 15,57 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.primary` | `bg.danger-subtle` | 15,57 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.primary` | `bg.warning-subtle` | 15,57 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.secondary` | `bg.page` | 13,22 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.secondary` | `bg.surface` | 12,07 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.secondary` | `bg.muted` | 10,37 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.secondary` | `bg.brand-subtle` | 11,28 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.secondary` | `bg.success-subtle` | 12,07 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.secondary` | `bg.danger-subtle` | 12,07 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.secondary` | `bg.warning-subtle` | 12,07 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.muted` | `bg.page` | 10,14 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.muted` | `bg.surface` | 9,26 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.muted` | `bg.muted` | 7,95 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.muted` | `bg.brand-subtle` | 8,65 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.muted` | `bg.success-subtle` | 9,26 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.muted` | `bg.danger-subtle` | 9,26 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.muted` | `bg.warning-subtle` | 9,26 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.brand` | `bg.page` | 10,45 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.brand` | `bg.surface` | 9,54 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.brand` | `bg.muted` | 8,20 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.brand` | `bg.brand-subtle` | 8,92 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.brand` | `bg.success-subtle` | 9,54 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.brand` | `bg.danger-subtle` | 9,54 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.brand` | `bg.warning-subtle` | 9,54 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.success` | `bg.page` | 8,17 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.success` | `bg.surface` | 7,46 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.success` | `bg.muted` | 6,41 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.success` | `bg.brand-subtle` | 6,97 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.success` | `bg.success-subtle` | 7,46 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.success` | `bg.danger-subtle` | 7,46 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.success` | `bg.warning-subtle` | 7,46 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.danger` | `bg.page` | 9,81 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.danger` | `bg.surface` | 8,96 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.danger` | `bg.muted` | 7,70 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.danger` | `bg.brand-subtle` | 8,37 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.danger` | `bg.success-subtle` | 8,96 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.danger` | `bg.danger-subtle` | 8,96 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.danger` | `bg.warning-subtle` | 8,96 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.warning` | `bg.page` | 11,15 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.warning` | `bg.surface` | 10,18 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.warning` | `bg.muted` | 8,75 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.warning` | `bg.brand-subtle` | 9,52 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.warning` | `bg.success-subtle` | 10,18 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.warning` | `bg.danger-subtle` | 10,18 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.warning` | `bg.warning-subtle` | 10,18 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.info` | `bg.page` | 10,32 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.info` | `bg.surface` | 9,43 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.info` | `bg.muted` | 8,10 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.info` | `bg.brand-subtle` | 8,81 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.info` | `bg.success-subtle` | 9,43 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.info` | `bg.danger-subtle` | 9,43 : 1 | 4,50 : 1 | ok |
| dark | text on backgrounds | `text.info` | `bg.warning-subtle` | 9,43 : 1 | 4,50 : 1 | ok |
| dark | text on brand | `text.on-brand` | `brand.primary` | 6,88 : 1 | 4,50 : 1 | ok |
| dark | text on brand | `text.on-brand` | `bg.danger` | 4,95 : 1 | 4,50 : 1 | ok |
| dark | non-text on surface and page | `brand.primary` | `bg.surface` | 6,28 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `brand.primary` | `bg.page` | 6,88 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `bg.danger` | `bg.surface` | 4,52 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `bg.danger` | `bg.page` | 4,95 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `status.success` | `bg.surface` | 3,39 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `status.success` | `bg.page` | 3,71 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `status.danger` | `bg.surface` | 3,52 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `status.danger` | `bg.page` | 3,86 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `status.warning` | `bg.surface` | 3,39 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `status.warning` | `bg.page` | 3,71 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `focus.ring` | `bg.surface` | 6,28 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `focus.ring` | `bg.page` | 6,88 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `border.control` | `bg.surface` | 5,33 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `border.control` | `bg.page` | 5,83 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `border.brand` | `bg.surface` | 6,28 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `border.brand` | `bg.page` | 6,88 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `border.success` | `bg.surface` | 7,46 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `border.success` | `bg.page` | 8,17 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `border.danger` | `bg.surface` | 4,52 : 1 | 3,00 : 1 | ok |
| dark | non-text on surface and page | `border.danger` | `bg.page` | 4,95 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.primary` | `bg.page` | 17,06 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.primary` | `bg.surface` | 15,57 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.primary` | `bg.muted` | 13,38 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.primary` | `bg.brand-subtle` | 14,56 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.primary` | `bg.success-subtle` | 15,57 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.primary` | `bg.danger-subtle` | 15,57 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.primary` | `bg.warning-subtle` | 15,57 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.secondary` | `bg.page` | 13,22 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.secondary` | `bg.surface` | 12,07 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.secondary` | `bg.muted` | 10,37 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.secondary` | `bg.brand-subtle` | 11,28 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.secondary` | `bg.success-subtle` | 12,07 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.secondary` | `bg.danger-subtle` | 12,07 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.secondary` | `bg.warning-subtle` | 12,07 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.brand` | `bg.page` | 10,45 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.brand` | `bg.surface` | 9,54 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.brand` | `bg.muted` | 8,20 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.brand` | `bg.brand-subtle` | 8,92 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.brand` | `bg.success-subtle` | 9,54 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.brand` | `bg.danger-subtle` | 9,54 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.brand` | `bg.warning-subtle` | 9,54 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.info` | `bg.page` | 10,32 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.info` | `bg.surface` | 9,43 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.info` | `bg.muted` | 8,10 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.info` | `bg.brand-subtle` | 8,81 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.info` | `bg.success-subtle` | 9,43 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.info` | `bg.danger-subtle` | 9,43 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.info` | `bg.warning-subtle` | 9,43 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.success` | `bg.page` | 8,17 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.success` | `bg.surface` | 7,46 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.success` | `bg.muted` | 6,41 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.success` | `bg.brand-subtle` | 6,97 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.success` | `bg.success-subtle` | 7,46 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.success` | `bg.danger-subtle` | 7,46 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.success` | `bg.warning-subtle` | 7,46 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.warning` | `bg.page` | 11,15 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.warning` | `bg.surface` | 10,18 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.warning` | `bg.muted` | 8,75 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.warning` | `bg.brand-subtle` | 9,52 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.warning` | `bg.success-subtle` | 10,18 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.warning` | `bg.danger-subtle` | 10,18 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.warning` | `bg.warning-subtle` | 10,18 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.danger` | `bg.page` | 9,81 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.danger` | `bg.surface` | 8,96 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.danger` | `bg.muted` | 7,70 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.danger` | `bg.brand-subtle` | 8,37 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.danger` | `bg.success-subtle` | 8,96 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.danger` | `bg.danger-subtle` | 8,96 : 1 | 3,00 : 1 | ok |
| dark | icons on backgrounds | `text.danger` | `bg.warning-subtle` | 8,96 : 1 | 3,00 : 1 | ok |
| dark | focus ring and control border on muted and brand-subtle | `focus.ring` | `bg.muted` | 5,40 : 1 | 3,00 : 1 | ok |
| dark | focus ring and control border on muted and brand-subtle | `focus.ring` | `bg.brand-subtle` | 5,87 : 1 | 3,00 : 1 | ok |
| dark | focus ring and control border on muted and brand-subtle | `border.control` | `bg.muted` | 4,58 : 1 | 3,00 : 1 | ok |
| dark | focus ring and control border on muted and brand-subtle | `border.control` | `bg.brand-subtle` | 4,98 : 1 | 3,00 : 1 | ok |
| dark | text on accent | `text.on-accent` | `bg.accent` | 10,64 : 1 | 4,50 : 1 | ok |
| dark | text on inverse | `text.on-inverse` | `bg.inverse` | 17,77 : 1 | 4,50 : 1 | ok |
| dark | text on staging | `text.on-staging` | `bg.staging` | 10,64 : 1 | 4,50 : 1 | ok |
| dark | indicator and focus on inverse | `bg.accent` | `bg.inverse` | 10,64 : 1 | 3,00 : 1 | ok |
| dark | indicator and focus on inverse | `focus.on-inverse` | `bg.inverse` | 10,64 : 1 | 3,00 : 1 | ok |
| dark | navigation indicator on surface and page | `border.nav-active` | `bg.surface` | 9,54 : 1 | 3,00 : 1 | ok |
| dark | navigation indicator on surface and page | `border.nav-active` | `bg.page` | 10,45 : 1 | 3,00 : 1 | ok |
| dark | navigation indicator on surface and page | `border.nav-active` | `bg.brand-subtle` | 8,92 : 1 | 3,00 : 1 | ok |
| beide | gradient with white text | `primitive.white` | `gradient.brand` | 5,38 : 1 | 4,50 : 1 | ok |
| beide | gradient with white text | `primitive.white` | `gradient.landing` | 5,18 : 1 | 4,50 : 1 | ok |
<!-- kontrast-richtung-b:end -->
