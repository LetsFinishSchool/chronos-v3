---
title: K-012 und Wireframe-Regeln nach dem Designentwurf
datum: 2026-12-12
betrifft: docs/arc42/08-konzepte/K-012-design-system-und-barrierefreiheit.md, designs/README.md
art: änderung
status: angenommen
---

## Beobachtung
Ticket 210 legt zwei Gestaltungsrichtungen als Prototyp in `designs/entwurf/` ab (A „Lagerfeuer“, B „Kompass“, Empfehlung A). Beide halten K-012 ein, brauchen aber Festlegungen, die K-012 heute nicht kennt: ein Layoutmaß für die mittige Inhaltsspalte, Höhen für Bedienelemente und Leisten, Bewegungstokens, neue semantische Flächen (Hervorhebung, Staging-Band, Abdunklung, in B eine kräftige Farbfläche), eine Regel für den aktiven Navigationspunkt, zusätzliche Regeln für den Tokentest und neue Symbole. Richtung A bringt außerdem eine zweite Schrift (Nunito). Quellen: `designs/entwurf/README.md`, `designs/entwurf/token-vorschlag.md`, `designs/entwurf/richtung-*/tokens.json`, `designs/entwurf/tools/tokens.mjs`.

Gemessen mit der Logik des Tokentests: A 274 Paare, B 280 Paare, keine Unterschreitung in beiden Modi. Für beide Richtungen mussten hell `text.success` und `text.warning` eine Stufe dunkler werden (green 800, amber 800), weil der wärmere `bg.muted` sie sonst auf 4,2 bis 4,4 : 1 drückt.

## Vorschlag
Erst nach der Wahl der Richtung durch den Product Owner übernehmen; Teile, die nur für eine Richtung gelten, sind markiert.

**K-012 Abschnitt 1 (Tokens)**
- Weitere Tokens ergänzen: „Layoutmaße (`size.text-max` = 576 px für Fließtext, `size.content-max` = 720 px für die mittige Inhaltsspalte ab `breakpoint.tablet`, `size.control` = 44 px für Buttons und Felder, `size.bar` = 64 px für Kopfzeile und Leisten), Bewegung (`motion.duration-*`, `motion.easing-*`)“.
- Semantische Tokens um `bg.accent`/`text.on-accent`, `bg.staging`/`text.on-staging`, `border.nav-active` und `overlay.scrim` erweitern; nur B: `bg.inverse`, `text.on-inverse`, `focus.on-inverse`.
- Nur A: „Typografie: Inter für Fließtext, Nunito für Überschriften, Navigation und Wortmarke (`typography.family-display`), beide lokal ausgeliefert (OFL)“ statt „Typografie (Inter)“.

**K-012 Abschnitt 2 (Regeln), neue Punkte**
- **Bewegung:** Übergänge und Animationen nur unter `prefers-reduced-motion: no-preference`; ohne sie wechseln Ansichten sofort. Keine Information steckt nur in Bewegung.
- **Aktiver Navigationspunkt:** zusätzlich zur Farbe eine Fläche oder ein Balken in `border.nav-active` (mindestens 3 : 1) und fette Schrift, dazu `aria-current="page"`.
- **Eigene Flächen:** Auf `bg.accent`, `bg.staging` (und in B `bg.inverse`) steht nur ihr Partnertext (`text.on-*`), wie heute bei `bg.danger`.

**K-012 Abschnitt 3 (Prüfung)**
- Tokentest um die Regeln aus `designs/entwurf/tools/tokens.mjs` (`EXTRA_RULES`) ergänzen: `text.on-accent` auf `bg.accent`, `text.on-staging` auf `bg.staging`, `text.on-inverse` auf `bg.inverse` (4,5 : 1); `bg.accent` und `focus.on-inverse` auf `bg.inverse` (3 : 1, B); `border.nav-active` auf `bg.surface`, `bg.page`, `bg.brand-subtle` (3 : 1).

**K-012 Abschnitt 5 (Symbole)**
- Zeilen ergänzen: `calendar` (Termine), `vote` (Terminfindungen), `tent` (Veranstaltungen), `users` (Teams), `message-circle` (Nachrichten), `settings` (Einstellungen), `ellipsis` (Mehr, A) bzw. `layout-grid` (Menü, B), `log-in`, `log-out`, `chevron-right`, `arrow-right`, `sparkles` (Rückfall für „Kommt bald“); Navigation 24 px, Links 16 px, Buttons 20 px.

**Wireframe-Regeln (K-012 Abschnitt 4 und `designs/README.md`)**
- Der App-Rahmen (Navigation je Größe, Kopfzeile, Staging-Band) wird eine gemeinsame Komponente in S105. Story-Wireframes zeichnen ihn nur noch als Platzhalter mit Namen und konzentrieren sich auf den Inhalt in der mittigen Spalte (`size.content-max`).
- Wireframes bleiben bewusst schlicht und zeigen Layout und Zustände; das Aussehen kommt aus der gewählten Richtung (Tokens, Komponenten). `designs/README.md` verweist dafür auf `designs/entwurf/` als Referenz, bis die Richtung in Tokens und Komponenten übernommen ist.
- Dialoge erscheinen unter `breakpoint.tablet` als Bottom Sheet, darüber mittig (heute nur in S9 entschieden, wird allgemeine Regel).

## Wirkung
- `designs/tokens/tokens.json`: Änderungen der gewählten Richtung übernehmen (eigener Design-System-Task), danach `tokens.css` neu erzeugen.
- `frontend/app/src/lib/tokens/contrast.test.ts`: neue Regeln und Ausschlüsse; `generate-css.ts`: `font-family` und `letter-spacing` der Textstile, `cubicBezier`.
- Komponenten: App-Rahmen mit Navigation je Größe, Menüs, Seitenkopf, Kacheln, „Kommt bald“; Frontend-Tasks für Schrift (nur A) und Bewegung.
- Fluent-Kataloge: neue Texte laut Liste in `designs/entwurf/README.md`.
- Bestehende Wireframes S9, S10, S12, S29 behalten ihren Inhalt; die Menüleiste aus S29 wird vom neuen App-Rahmen abgelöst.

## Entscheidung (Mensch)
- 2026-12-13 (Product Owner): angenommen für Richtung A „Lagerfeuer“; Teile nur für B entfallen. Übernahme in `docs/` (K-012, `designs/README.md`) als Task #220 beauftragt, Tokens und Tokentest in #221.
- 2026-12-13: in `docs/` übernommen mit #220: K-012 Abschnitte 1, 2 (neue Regeln 10 bis 12; die doppelt vergebene Regel 8 „Gefahr-Fläche“ heißt jetzt Regel 9), 3 und 5, Risiken; `designs/README.md` mit Abschnitt „Designentwurf“ und den Regeln App-Rahmen und Bottom Sheet. K-012 Abschnitt 4 blieb unverändert, die Wireframe-Regeln stehen nur in `designs/README.md`. In die Symboltabelle kamen nur die Symbole des App-Rahmens (`calendar`, `users`, `ellipsis`, `log-out`, `chevron-right`, `arrow-right`); `vote`, `tent`, `message-circle`, `settings`, `sparkles` und `log-in` fehlen bewusst (Termin-Stories, keine „Kommt bald“-Platzhalter in Produktion; `log-in` braucht ein Design-System-Ticket, falls der Anmelden-Button es zeigen soll).
