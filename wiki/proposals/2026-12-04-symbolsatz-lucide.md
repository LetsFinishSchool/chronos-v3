---
title: Symbolsatz Lucide in K-012
datum: 2026-12-04
betrifft: docs/arc42/08-konzepte/K-012-design-system-und-barrierefreiheit.md
art: änderung
status: angenommen
---

## Beobachtung
Das Design-System legt keinen Symbolsatz fest. Im Wireframe S29 (Ticket 155) fehlt ein Symbol für das Konto-Menü; in S105 (Ticket 119) sind die Symbole der Alerts, Buttons und Schließen-Buttons Platzhalter aus Linien. K-012 nennt Symbole nur in Regel 2 („Symbol oder Text“) und kennt weder Quelle noch Größen. Das bisherige Figma-Design nutzte 78 Lucide-Symbole à 24 px.

Der Product Owner hat am 2026-12-04 (Ticket 167) entschieden: Symbolsatz **Lucide**, Einbindung über das npm-Paket **`@lucide/svelte`**, Größenstufen 16/20/24 px, Strichstärke 2 px, Farbe über `currentColor`. `designs/tokens/tokens.json` enthält dazu die Tokens `size.icon-sm`, `size.icon-md`, `size.icon-lg`; der Tokentest prüft die Symbolfarben.

## Vorschlag
In K-012 Abschnitt 1 nach der Zeile „Weitere Tokens“ ergänzen (und `size.icon-*` in „Layoutmaße“ aufnehmen, z. B. „Layoutmaße (`size.text-max` …) und Symbolgrößen (`size.icon-sm|md|lg`)“):

> - Symbole: Lucide ([lucide.dev](https://lucide.dev), Lizenz ISC, Linienstil), im Frontend über das npm-Paket `@lucide/svelte` (Svelte-5-Komponenten). Nur einzeln und namentlich importierte Symbole (kein `import * as`, keine Auswahl per Zeichenfolge zur Laufzeit), damit nur sie im Bundle landen. Der Satz ist die einzige Symbolquelle; eigene Zeichen entstehen nur nach Entscheidung des Product Owners.
> - Größen: `size.icon-sm` = 16 px (Fließtext, Badge), `size.icon-md` = 20 px (Button), `size.icon-lg` = 24 px (Alert, Icon-Button). Strichstärke fest 2 px, unabhängig von der Größe (`absoluteStrokeWidth`). Andere Größen gibt es nicht.
> - Farbe: Symbole erben die Textfarbe (`currentColor`) und werden über die semantischen Texttokens eingefärbt (`text.primary`, `text.secondary`, `text.brand`, `text.info`, `text.success`, `text.warning`, `text.danger`, auf `brand.primary` `text.on-brand`). Eigene Symbolfarben gibt es nicht. Der Tokentest prüft die Texttokens ohne `text.on-brand` auf jedem Hintergrund mit mindestens 3 : 1 (SC 1.4.11, Regel „icons on backgrounds“; als Text gelten für dieselben Tokens 4,5 : 1); `text.on-brand` wird gegen `brand.primary` mit 4,5 : 1 geprüft.

In K-012 Abschnitt 2 als Regel 8 ergänzen:

> 8. **Symbole:** Ein Symbol ist nie der alleinige Bedeutungsträger (Regel 2). Ein Symbol neben sichtbarem Text ist dekorativ (`aria-hidden="true"`). Ein Bedienelement, das nur ein Symbol zeigt (Icon-Button), hat eine Textbeschriftung (`aria-label` mit Fluent-Schlüssel) und mindestens 24 × 24 px Zielgröße (Regel 6).

## Symbole
Lucide-Namen, die Wireframes und Komponenten nutzen. Die Größe richtet sich nach dem Bauteil: dieselben Symbole stehen im Button mit 20 px, im Icon-Button mit 24 px. Neue Symbole kommen nur über ein Design-System-Ticket hinzu, damit die Liste die einzige Quelle bleibt.

| Verwendung | Lucide-Name | Größe | Farbe |
|---|---|---|---|
| Alert Info | `info` | 24 px | `text.info` |
| Alert Erfolg | `circle-check` | 24 px | `text.success` |
| Alert Warnung | `triangle-alert` | 24 px | `text.warning` |
| Alert Fehler | `circle-x` | 24 px | `text.danger` |
| Schließen (Alert, Dialog, Bottom Sheet) | `x` | 24 px | `text.secondary` |
| Konto-Menü (S29, Ticket 155) | `circle-user` | 24 px (Icon-Button) | Textfarbe des Icon-Buttons |
| Hinzufügen | `plus` | 20 px (Button) | Textfarbe des Buttons |
| Bestätigen, Speichern | `check` | 20 px (Button) | Textfarbe des Buttons |
| Bearbeiten | `pencil` | 24 px (Icon-Button) | Textfarbe des Icon-Buttons |
| Neu laden | `refresh-cw` | 20 px (Button) | Textfarbe des Buttons |

## Wirkung
- Ein Folgetask bindet `@lucide/svelte` in `frontend/` ein (Abhängigkeitsprüfung, `npm audit`, Bundle-Größe, Prüfung von `absoluteStrokeWidth`) und ersetzt vorhandene Symbole in Komponenten.
- Der Wireframe S29 nennt das Konto-Symbol (`circle-user`) im Folgeschritt von Ticket 155.
- Die Prüfung der Wireframes (`check.py`) liest die Token-Namen aus `tokens.json`, `{size.icon-*}` ist damit in Beschriftungen gültig; `tokens.css` enthält `--size-icon-sm|md|lg`.
- Lucide steht unter ISC (permissiv, der Lizenztext liegt dem Paket bei); einzelne Symbole (`info`, `check`, `plus`, `x`, `triangle-alert`, `circle-x`) stammen aus Feather und stehen unter MIT. Beide Lizenzen verlangen nur den Urheberrechtsvermerk in Kopien. `deny.toml` betrifft nur Cargo; für npm gilt die Abhängigkeitsprüfung im Folgetask.

## Entscheidung (Mensch)
Angenommen am 2026-12-06 (Freigabe in der Session zu Ticket 167) und in K-012 umgesetzt: Abschnitt 1 (Symbole, Symbolgrößen, Symbolfarbe), Regel 8 in Abschnitt 2 und die Symbolliste als neuer Abschnitt 5.
