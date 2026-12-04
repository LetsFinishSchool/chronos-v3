---
title: Gefahr-Button im Dunkelmodus (status.danger reicht nicht)
datum: 2026-12-04
betrifft: designs/wireframes/S105-basiskomponenten, docs/arc42/08-konzepte/K-012-design-system-und-barrierefreiheit.md
art: änderung
status: angenommen   # Mensch setzt: angenommen | abgelehnt | zurückgestellt
---

## Beobachtung
Der Wireframe S105 (#119) legt den Gefahr-Button als Fläche `status.danger` mit Text `text.on-brand` fest. Im Dunkelmodus ist `status.danger` #DC2626 und `text.on-brand` #171717; das ergibt etwa 3,8 : 1, axe meldet `color-contrast` (Vorschau aus #121, 320/768/1280 px, dunkel). Der Tokentest prüft dieses Paar nicht.

## Vorschlag
Gefahr-Button mit Fläche `border.danger` statt `status.danger` (hell #DC2626 wie bisher, dunkel #EF4444, etwa 4,8 : 1 mit `text.on-brand`). Alternativ ein eigenes Token `bg.danger` je Modus. Der Wireframe und das Paar `text.on-brand` auf der Gefahr-Fläche gehören in den Tokentest.

## Wirkung
`Button.svelte` nutzt `--border-danger` als Fläche (umgesetzt in #121, Abweichung vom Wireframe). Mit einem eigenen Token entfällt die Zweckentfremdung eines Rahmen-Tokens.

## Entscheidung (Mensch)
Angenommen am 2026-12-04 vom Product Owner mit eigenem Token `bg.danger` (hell red 600 #DC2626, dunkel red 500 #EF4444; 4,83 bzw. 4,76 : 1 mit `text.on-brand`). Umgesetzt in #121 (PR 154): `tokens.json`, `tokens.css`, Kontrasttest (Paar `text.on-brand` auf `bg.danger`, `bg.danger` auf Fläche und Seite), `Button.svelte`, Wireframe S105 und K-012 Regel 8.
