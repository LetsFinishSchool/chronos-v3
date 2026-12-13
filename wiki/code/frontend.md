---
title: Frontend-Gerüst (Svelte, statischer Build, Auslieferung, Tests)
type: code
sources:
  - issue:#103
  - issue:#116
  - issue:#117
  - issue:#142
  - frontend/packages/api/test/error-codes.test.ts
  - frontend/packages/api/test/team-endpunkte.test.ts
  - crates/core/src/error.rs
  - frontend/packages/api/scripts/generate.mjs
  - frontend/packages/api/src/client.ts
  - issue:#47
  - frontend/app/src/lib/i18n.svelte.ts
  - frontend/app/src/lib/catalog.ts
  - frontend/scripts/generate-message-keys.mjs
  - issue:#106
  - issue:#120
  - issue:#121
  - issue:#122
  - issue:#168
  - issue:#97
  - frontend/app/src/routes/teams/+page.svelte
  - frontend/app/src/lib/teams/
  - frontend/e2e/teams.spec.ts
  - frontend/e2e/teams-a11y.spec.ts
  - issue:#98
  - frontend/e2e/story-team.spec.ts
  - frontend/e2e/support/db.ts
  - frontend/e2e/support/teams.ts
  - issue:#190
  - issue:#196
  - frontend/app/src/lib/teams/TeamDeleteDialog.svelte
  - frontend/e2e/story-team-delete.spec.ts
  - frontend/app/src/lib/teams/tree.ts
  - frontend/app/src/lib/teams/TeamTree.svelte
  - issue:#161
  - issue:#211
  - frontend/app/src/lib/components/Dialog.svelte
  - frontend/e2e/components/dialog.spec.ts
  - frontend/app/src/lib/session-controller.ts
  - frontend/app/src/lib/session.svelte.ts
  - frontend/app/src/lib/auth.ts
  - frontend/app/src/lib/shell/
  - frontend/app/src/routes/+page.svelte
  - frontend/app/preview/SessionPreview.svelte
  - frontend/e2e/auth.spec.ts
  - frontend/e2e/components/session.spec.ts
  - frontend/packages/api/src/session.ts
  - frontend/app/src/lib/components/Icon.svelte
  - frontend/app/src/lib/components/Icon.test.ts
  - frontend/app/src/lib/components/
  - frontend/app/preview/Preview.svelte
  - frontend/app/vite.preview.config.ts
  - frontend/e2e/components/preview.spec.ts
  - frontend/e2e/components/fields.spec.ts
  - frontend/e2e/components/dialog.spec.ts
  - frontend/app/src/lib/tokens/generate-css.ts
  - frontend/e2e/tokens.spec.ts
  - frontend/app/src/lib/tokens/contrast.test.ts
  - frontend/playwright.config.ts
  - frontend/e2e/support/axe.ts
  - frontend/scripts/bundle-size.mjs
  - .github/workflows/ci.yml
  - docs/arc42/09-entscheidungen/ADR-007-frontend-spa-svelte.md
  - frontend/package.json
  - frontend/app/vite.config.ts
  - crates/web/src/lib.rs
  - crates/chronos/src/main.rs
  - Dockerfile
confidence: hoch
last-verified: 2026-12-13
---

# Frontend-Gerüst (#103), Tests (#116), API-Paket (#117, #142) und Teamseite (#97)

## Aufbau
- `frontend/` ist npm-Workspace-Wurzel (`app`, `packages/*`), Anwendung in `frontend/app/`. Exakte Versionen (`.npmrc` `save-exact=true`), `package-lock.json` im Repo, Node 22.
- SvelteKit nur für Routing und `adapter-static` (`fallback: "index.html"`); `ssr = false`, `prerender = false` in `+layout.ts`. Build nach `frontend/app/build`.
- Texte nur über `t(key, args?)` aus `#lib/i18n` (`src/lib/i18n.svelte.ts`), siehe Abschnitt „Mehrsprachigkeit (#47)“.
- Ladehülle (Wireframe „Laden“, Text bewusst nicht aus `t()`, siehe Wireframe-Hinweis) steht statisch in `src/app.html`; `+layout.svelte` entfernt sie beim Mounten, sonst stünde sie als zweites `h1` neben der Seite (Svelte räumt das Ziel nicht).

## Auslieferung
- `chronos_web::router(frontend_dir, frame)`: `/healthz`, `/api` und `/api/…` (alle Methoden) → 404, alles andere `ServeDir` mit Fallback `index.html` (Status 200, GET und HEAD). Assets (`/_app/…` und bekannte Dateiendungen) ohne Treffer liefern 404 statt Shell, sonst bekäme ein alter Browser-Cache HTML als Skript; Seitenpfade mit Punkt (`/x/ab.cd`) bleiben Shell. `Cache-Control`: `no-cache` für Shell und sonstige Antworten, `immutable` für `/_app/immutable/…`.
- `chronos serve` liest `CHRONOS_FRONTEND_DIR` (Standard `frontend/app/build`, relativ zum Arbeitsverzeichnis) und prüft, dass `index.html` existiert; sonst `Failure::Config`, Exit 1, **vor** dem Datenbankzugriff. Tests, die `serve` starten, setzen die Variable auf `crates/chronos/tests/fixtures/frontend`.

## Image
- `Dockerfile` hat eine Stage `frontend` (`node:22.21.1-trixie-slim`, `npm ci`, `npm run build`); der Build liegt im Image unter `/usr/local/share/chronos/frontend`, `CHRONOS_FRONTEND_DIR` ist per `ENV` darauf gesetzt. Nötig, weil das distroless-Image keinen sinnvollen Arbeitsordner für den relativen Standardpfad hat und `serve` sonst nicht startet. #104 hatte das Frontend noch nicht enthalten.
- `.dockerignore` hält `node_modules`, Build und `.svelte-kit` aus dem Kontext. Die Node-Version steht in `frontend/.node-version` und im `FROM` und muss gemeinsam angehoben werden.

## Router-Wrapper (#116)
- `src/lib/router/Router.svelte` steht im Wurzel-Layout: nach jedem `afterNavigate` (außer dem ersten Laden, `type === "enter"`) Fokus auf die `h1` (`tabindex="-1"` wird gesetzt) und `document.title` in eine Live-Region (`role="status"`, `aria-live="polite"`). Seiten brauchen nur eine `h1` und einen `<title>`. Wegen `#lib/*.svelte` in `imports` von `app/package.json` importierbar.

## Tests (#116)
- `frontend/e2e/` mit `@playwright/test` (nur Chromium), Konfiguration `frontend/playwright.config.ts`. `webServer` startet `cargo run -p chronos -- serve` auf `127.0.0.1:4318` mit `CHRONOS_FRONTEND_DIR=frontend/app/build`; nötig sind gebauter Frontend-Build, migrierte Datenbank und `DATABASE_URL_APP` in der Umgebung. Lokal: `npm --prefix frontend run test:e2e`. Die Config nutzt `__dirname`, da `frontend/package.json` kein ESM ist (`import.meta` scheitert).
- Tests sprechen die Seite nur über `getByRole`/`getByLabel` an (V-5). `e2e/support/axe.ts`: `expectNoA11yViolations(page)` (WCAG 2.2 AA, Tags `wcag2a`…`wcag22aa`), Meldung mit Regel, Wirkung, Elementen. Gegenprobe in `a11y.spec.ts` fügt ein Bild ohne `alt` per `page.evaluate` ein. `navigation.spec.ts` prüft Fokus und Live-Region; ohne `<Router />` im Layout schlägt er fehl (lokal geprüft).
- `scripts/bundle-size.mjs` (`npm run bundle-size`): gzip-Größe von JS/CSS je Datei und gesamt, auch in `$GITHUB_STEP_SUMMARY`; kein Budget (ADR-007, folgt mit Messwerten). Stand: etwa 36 KB gesamt.
- CI-Job `frontend` in `ci.yml`: `npm ci`, `npm audit --audit-level=high --omit=dev` (`continue-on-error`, nur Hinweis), Build, Bundle-Größe, Playwright-Installation, Migration, Tests, Bericht als Artefakt bei Fehler. Nicht in `needs` von `deploy`.
- Lokaler Lauf im Agenten-Setup: Postgres über Socket-Workaround (siehe `code/datenbank-und-migrationen.md`), `DATABASE_URL_APP=…?host=/tmp/…` und `SQLX_OFFLINE=true` exportieren.

## API-Paket `@chronos/api` (#117)
- Kette: `chronos schema` (Unterbefehl, stdout, ohne Datenbank; Dokument `{"operations": [...]}` aus `Frame::schema_document()`, sortiert nach Name) → `frontend/packages/api/schema.json` (eingecheckt) → `scripts/generate.mjs` (`npm -w @chronos/api run generate`) → `src/generated/types.ts` und `operations.ts` (eingecheckt, Kopf „Generated, do not edit“). Neu erzeugen: `cargo run -q -p chronos -- schema > frontend/packages/api/schema.json`, dann `generate`.
- Generator: Typnamen aus dem Operationsnamen (`notes.create` → `NotesCreateParams`/`NotesCreateResult`); `$defs` aller Operationen werden zu einem Pool zusammengeführt (gleicher Name, anderer Inhalt → Fehler). Ohne Operationen entstehen gültige leere Dateien (`Operations {}`, `OperationName` = `never`).
- `call(name, params, { fetch?, baseUrl? })` in `src/client.ts`: `POST /api/v1/operations/<name>` (seit #96, Server siehe [HTTP-Endpunkt](http-endpunkt-operationen.md)); Operationen ohne Parameter bekommen `{}`. `createCall<M>()` erlaubt Tests mit Beispiel-Operationen.
- Fehler (#142): `ApiError` mit `code`, `status`, `params` (nur Textwerte, sonst `{}`) und `correlationId` aus dem Körper `{ code, params, correlation_id }`. Ein Körper ohne `code` (HTML, Proxy-Fehler) ist `invalid_response` mit Status, ein Netzfehler `network`. `SERVER_ERROR_CODES` listet die Server-Codes; der Test `error-codes.test.ts` liest `ErrorCode::as_str` in `crates/core/src/error.rs` und scheitert bei jeder Abweichung (ein neuer Code im Server zwingt zur Ergänzung im Client). `ApiErrorCode` ist bewusst offen (`… | (string & {})`): Der Server kennt für Berechtigung (403) und Konflikt (409) keinen eigenen Code, ein späterer soll ohne Clientänderung ankommen; der Client wertet den Status nicht aus. Berechtigung heißt heute `unauthenticated` (401), `test_principal_forbidden` oder `invalid_origin` (403, CSRF-Schutz seit #158), nicht gefunden `not_found` (404, auch für fremde Teams), Validierung `validation_error` (422, `params.field`/`params.reason`).
- Der Platzhalterhinweis im Kopf von `client.ts` und der Platzhalterpfad `/api/<name>` waren schon mit #96 weg; #142 hat nur noch die Fehlerabbildung und die Tests im Format von #96 ergänzt (`team-endpunkte.test.ts` mit den echten, erzeugten `team.*`-Operationen). Der Client sendet keinen `X-Correlation-Id` (der Server ignoriert ihn).
- Tests (vitest): Generator-Snapshot gegen `test/fixtures/schema.json` (Dateisnapshots in `test/fixtures/generated/`, auch von `tsc` geprüft, Kopie des Beispielschemas aus dem Rahmen-Snapshot: bei Schemaänderung dort nachziehen), Typtests per `@ts-expect-error` (`npm run typecheck`), Fake-`fetch`, Test gegen `svelte`/`@sveltejs/*`-Importe (V-1, statt Lint-Regel).
- CI: im Job `frontend` nach dem Rust-Cache Schema und Typen neu erzeugen, `git diff --exit-code -- .`, `typecheck`, `test`. Gegenprobe lokal gezeigt: veraltete eingecheckte Datei → Exit 1. Steht der Schritt vor `cargo run`, braucht er `SQLX_OFFLINE`.
- Der Test `framework-frei` und `tsc` brauchen `@types/node` (22.x); `frontend/packages/*/node_modules` ist gitignoriert (Vite-Cache `.vite`).

## Unit-Tests und Tokentest (#106)
- Vitest 5.1.2 (exakt) in `frontend/app`, Konfiguration im `test`-Block von `vite.config.ts` (`defineConfig` aus `vitest/config`, nur `src/**/*.test.ts`, damit `e2e/` nicht erfasst wird). Skript `test:unit` in `app` und als Weiterleitung in `frontend/package.json`; CI-Schritt im Job `frontend` vor Playwright. Vitest scheitert ohne Testdatei mit Exit 1.
- `src/lib/tokens/resolve.ts`: Aliasauflösung (`{primitive.purple.600}`), Hex nach RGB, Farb-Token-Pfade; Wiederverwendung für die spätere CSS-Variablen-Erzeugung vorgesehen.
- `contrast.test.ts` liest `designs/tokens/tokens.json` per JSON-Import (kein `@types/node` nötig; `node:fs` scheitert in `svelte-check`). Paarverzeichnis als Daten (`RULES`, Selektoren `group.*`, `!`-Ausschluss), `EXCEPTIONS` für `border.default`; ein Abdeckungstest scheitert bei einem Token ohne Regel. Verläufe: weiß auf jeder 1-%-Stelle (sRGB-Interpolation), Grenze 4,5. „tight“ = bis 0,15 über der Grenze, Ausgabe per `console.info` (Vitest zeigt sie bestandener Tests im Standardreporter nicht immer, mit `--reporter=verbose` sichtbar).
- Gegenprobe (dunkel `text.danger` auf red 400): Test scheitert mit „FAIL text.danger on bg.muted (dark): 3.75 : 1, limit 4.5 : 1“ (und `bg.brand-subtle` 3.93). Heutige Datei: grün.

## Mehrsprachigkeit (#47)
- Kataloge `i18n/de/ui.ftl` und `i18n/en/ui.ftl` im Repo-Wurzelverzeichnis (gemeinsame Quelle mit dem Server, ADR-010), per `?raw` importiert; Vite `server.fs.allow: ["../.."]`. Kennungen ohne Punkt (`error-not-found-title`), weil der Punkt Attribute trennt.
- `catalog.ts` (reine Funktionen: `createBundle`, `translate` mit Rückfall `de`, dann Kennung plus `console.error`) und `i18n.svelte.ts` (Sprachtabelle `sources`, `$state` für die aktuelle Sprache, `setLanguage` lehnt unbekannte Tags ab und setzt `<html lang>`, Aushandlung mit `negotiateLanguages(..., strategy: "lookup")`, Standard `de`). `useIsolating: false` (LTR; sonst stören Steuerzeichen die Rollenabfragen).
- Typ `MessageKey` in `message-keys.ts` wird aus `de/ui.ftl` erzeugt (`npm run i18n:keys`, eingecheckt); CI-Schritt im Job `frontend` erzeugt neu und prüft `git diff --exit-code`. Gegenprobe lokal: zusätzliche Nachricht in `de` → Exit 1; Tippfehler im `t()`-Aufruf → `npm run check` scheitert.
- Tests: `catalog.test.ts` (Parität, Variablen, Syntax über `catalog-check.ts` mit `@fluent/syntax`, Fixtures für Rückfall und Plural), `i18n.test.svelte.ts` (Sprachwechsel, `$derived`); Playwright `e2e/i18n.spec.ts` (`en-GB`, `fr-FR`, axe in de und en).
- Stolpersteine: Der Laufzeit-Parser von `@fluent/bundle` überspringt Syntaxfehler still (`Junk`), nur doppelte Kennungen melden Fehler; geprüft wird deshalb im Test. `*.svelte.ts` braucht in `imports` einen eigenen Eintrag (`#lib/i18n`), Vitest-`include` zusätzlich `*.test.svelte.ts` für Runes in Tests. `$derived` in Tests nur in Closure lesen (sonst Warnung `state_referenced_locally`). Dockerfile kopiert `i18n/` nach `/i18n`, damit der relative Importpfad stimmt. Ladehülle in `app.html` bleibt deutsch. Bundle danach 41,3 KB gzip (vorher etwa 36).
- Lokale Playwright-Läufe: Postgres per Docker mit Socket-Verzeichnis, siehe `code/datenbank-und-migrationen.md`.

## Tokens als CSS-Variablen (#120)
- `npm run tokens:css` (in `frontend/` oder `frontend/app/`) führt `app/scripts/tokens-css.ts` mit Node-Bordmitteln aus (Type-Stripping, Node 22.18+; Importe daher mit `.ts`-Endung) und schreibt die committete `src/lib/tokens/tokens.css`. Die Umwandlung steckt in `generate-css.ts` (`generateCss`, nutzt `resolveColor` aus `resolve.ts`).
- Ausgabe: `:root` mit `color-scheme: light dark`, `semantic.light` und den geteilten Gruppen (`space`, `radius`, `typography`, `shadow`, `gradient`, `overlay`, `size`); `@media (prefers-color-scheme: dark)` nur mit `semantic.dark`. Namen = Pfad mit `-` (`--bg-page`, `--typography-heading-h1-font-size`, `typography.style` ohne `style`). `primitive` und `breakpoint` fehlen. Verläufe als `linear-gradient(to right, …)`.
- `tokens-css.test.ts` prüft Aktualität (Meldung „run npm run tokens:css“), Vollständigkeit beider Modi und den Dunkelblock. Die Datei kommt per `?raw`-Import; Vitest liefert CSS sonst leer, deshalb `test.css.include` in `vite.config.ts`. `#lib/*.css` steht in `imports` von `app/package.json`.
- Das Wurzel-Layout importiert `tokens.css` und setzt `body`, `main` (max. `--size-text-max`), `h1`, `p`, `a` nur über Variablen. `e2e/tokens.spec.ts` emuliert hell und dunkel, vergleicht den `body`-Hintergrund mit dem aufgelösten `bg.page` und läuft axe.
- Hex-Suche: außerhalb von `tokens.css` stehen Farbwerte nur noch in Testdaten (`*.test.ts`) und im Regex von `resolve.ts`, nicht in Komponenten, Styles oder `app.html`.

## Basiskomponenten und Vorschau (#121)
- `src/lib/components/`: `Button` (`variant`, `disabled`, `loading` → `disabled` + `aria-busy`, Standardtyp `button`), `Badge`, `Alert` (Rolle `alert` für warning/danger, sonst `status`; Schließen-Button nur mit `onclose`, Name aus `alert-close`), `Card` (`title`, `level`, Snippets `children`/`action`), `List` (generisch: `items`, Snippet `item`, `emptyText`, `loading`; immer `<ul>`, Zustände als `<li>`, Statustext aus `list-loading`). Nur Variablen aus `tokens.css`; `no-literal-colors.test.ts` verbietet Hex-, `rgb()`- und `hsl()`-Werte (per `import.meta.glob ?raw`, `node:fs` scheitert in `svelte-check`).
- Vorschau: `frontend/app/preview/` (`index.html`, `main.ts`, `Preview.svelte`), Build mit `vite.preview.config.ts` (nur `@sveltejs/vite-plugin-svelte`, kein SvelteKit) nach `app/build-preview` (gitignoriert), `npm run preview:build`; `vite preview` auf Port 4319. `npm run check:no-preview` (`scripts/check-no-preview.mjs`) prüft den Produktions-Build auf Dateien mit „preview“ im Pfad oder dem Titel der Vorschau; läuft in der CI nach dem Build.
- Playwright: Projekt `components` (`e2e/components/`, baseURL 4319). Playwright startet alle `webServer` auch bei `--project`; `playwright.config.ts` wählt sie deshalb nach `--project` in `process.argv` aus, damit `--project components` ohne Binary und Datenbank läuft. Das Projekt `chromium` ignoriert `components/**`.
- Fokus lässt sich nicht statisch zeigen; die Vorschau spiegelt den Fokusrahmen per Klasse `focus-demo` (axe prüft ihn mit), der Tastaturtest prüft die Erreichbarkeit.
- Gefahr-Button: Fläche `bg.danger` (hell red 600, dunkel red 500), nicht `status.danger` wie im ursprünglichen Wireframe; dunkel hätte das Paar mit `text.on-brand` axe nicht bestanden (etwa 3,7 : 1). Entscheidung PO 2026-12-04, `proposals/2026-12-04-gefahr-button-dunkel.md`; der Tokentest deckt das Paar jetzt ab (`bg.danger` ist aus der Regel „text on backgrounds“ ausgenommen).
- Info-Alert nutzt `bg.brand-subtle` und `text.info` für das Symbol; der Kontrast ist durch axe in beiden Modi geprüft (grün).

## Eingabefelder und Dialog (#122)
- `TextField`, `TextArea`, `Select`, `Checkbox`, `RadioGroup` (native Elemente, `bind:value`/`bind:checked`/`bind:group`, keine Validierung, V-1) und `Dialog`. Gemeinsam: `Field.svelte` (Beschriftung `label for`, Hinweis/Fehler, Rahmen `border-control`, Fokusring) und `FieldMessage.svelte` (Fehler mit Symbol `!` plus Text, Symbol `aria-hidden`); beide intern. Ids kommen aus `$props.id()`; das muss als eigene Variablendeklaration am Anfang stehen (nicht im Template-String).
- Der Fehlertext **ersetzt** den Hinweistext (wie im Wireframe, ein Zustand je Bild); `aria-describedby` zeigt auf die eine Meldung. Fehlermeldungen haben keine Live-Rolle (`alert` bliebe sonst in der Vorschau-Zählung); Ansagen sind Sache des V-1-Pakets.
- **`aria-invalid`** steht an Textfeld, Textbereich, Auswahl und Checkbox. An `RadioGroup` fehlt es bewusst: an `fieldset` (Rolle `group`) und `input type="radio"` ist es nicht erlaubt (Svelte-Warnung `a11y_role_supports_aria_props_implicit`); der Fehler kommt über die Beschreibung der Gruppe. Mit `role="radiogroup"` wäre `getByRole('group')` nicht mehr auffindbar.
- `Field` stylt das Steuerelement aus dem Snippet per `.field :global(.control)`; Mindesthöhen stehen deshalb in den Komponenten selbst (die Globalregel hätte höhere Spezifität). Checkbox und Radio sind `appearance: none` mit Haken/Punkt über `::before` (24 × 24 px), `Select` behält den nativen Pfeil. `required` wird nur an das native Element gereicht, ein sichtbares Pflichtzeichen gibt es nicht (der Wireframe zeigt keins).
- `Dialog`: `<dialog>` mit `showModal()` in einem `$effect` (`open` ist `$bindable`, `onclose` feuert bei jedem Schließen). Fokus beim Öffnen und die Rückgabe an den Auslöser leistet das native Verhalten; erstes bedienbares Element ist der Schließen-Button (`dialog-close`). Mobil volle Breite, ab 768 px `size.text-max` (die Zahl steht in der Media Query, Variablen gelten dort nicht). Die Abdunklung ist der Browser-Standard (`::backdrop`), es gibt kein Token dafür.
- Tests (`e2e/components/fields.spec.ts`, `dialog.spec.ts`, axe-Matrix in `preview.spec.ts` auch mit offenem Dialog). Gegenprobe: `show()` statt `showModal()` lässt die Tests zu Inertheit und Escape scheitern.
- Stolpersteine: `npm run preview:build` muss **vor** den Playwright-Läufen laufen (vite preview liefert den alten Build, ein laufender Preview-Server wird wiederverwendet). Playwright-Rollenlocator behandeln `inert` nicht als verborgen; Inertheit wird über einen erzwungenen Klick auf den Hintergrund und `:modal` geprüft. `toBeRequired` gibt es in dieser Playwright-Version nicht (`toHaveJSProperty("required", true)`). Tab vom letzten Element im modalen Dialog geht an die Browseroberfläche (`body` aktiv), nicht zurück an den Anfang. Der Tab-Test der Vorschau zählt alle Tabstopps (Buttons, Felder), nicht nur Buttons.

## Symbole: `Icon` (#168)
- `@lucide/svelte` 1.89.0 (exakt, ISC, `sideEffects: false`, Peer `svelte ^5`) in `app/package.json`. Dadurch verliert `svelte` in `package-lock.json` das Flag `dev`; `npm audit --audit-level=high --omit=dev` bleibt ohne Funde. npm 10.9.9 normalisiert die Lockdatei beim Installieren sonst nebenbei (`peer`-Flags, `libc`), das Rauschen wurde für den Commit herausgehalten (Unterschied Lucide-Lockdatei gegen reine Normalisierung per `diff`/`patch` auf die alte Lockdatei).
- `components/Icon.svelte`: `icon` (ein importiertes Lucide-Symbol, Typ `LucideIcon`) und `size` `sm|md|lg` (Standard `md`). Größe per `style="width: var(--size-icon-…)"`, weil Variablen in SVG-Attributen nicht gelten; Strich `strokeWidth={2}` mit `nonScalingStroke` (bleibt 2 px bei jeder Größe; `absoluteStrokeWidth` ist in Lucide veraltet), `stroke="currentColor"`, `aria-hidden="true"`. Das Symbol selbst importiert der Aufrufer namentlich: `import { CircleX } from "@lucide/svelte"` (Barrel mit `sideEffects: false`, Rollup schüttelt den Rest weg; die Vorschau enthält nur die sechs benutzten Symbole).
- Einsatz: `Alert` (Info/`CircleCheck`/`TriangleAlert`/`CircleX`, `lg`), Schließen-Buttons in `Alert` und `Dialog` (`X`, `lg`, Button bleibt 40 px mit Fluent-Namen), Feldfehler in `FieldMessage` (`CircleX`, `sm`; ersetzt das Platzhalter-`!`).
- Tests: `Icon.test.ts` (Vitest, `render` aus `svelte/server`, braucht kein DOM; prüft `aria-hidden`, `currentColor`, Strich, Token je Größe gegen `tokens.css`); E2E in `preview.spec.ts` (SVG, `aria-hidden`, 24 px, Schließen-Button 40 px) und `fields.spec.ts` (16 px); axe-Matrix unverändert grün.
- Das Produktions-Bundle blieb mit #168 bei 42,47 KB gzip, weil noch keine Seite Komponenten einband; die Vorschau wuchs nur um die sechs Symbole. Mit #97 bindet `/teams` Komponenten ein: etwa 56,9 KB gzip gesamt.

## Teamliste und Team anlegen (#97)
- Route `/teams` (`routes/teams/+page.svelte`, Überschrift „Meine Teams“), Link von der Startseite. Zustände als `$state`-Union `loading | error | ready`; leere Liste ist der Leerzustand mit „Erstes Team anlegen“. Der Button im Kopf ist nur im Ladezustand deaktiviert; auf Mobil zeigt er nur das Symbol, der Text bleibt per visuell verborgenem `span` als Name erhalten. Namen brechen mit `overflow-wrap: anywhere` um (32 Zeichen ohne Leerzeichen liefen bei 320 px über, der Test hat es aufgedeckt).
- Client-Schicht `src/lib/teams/api.ts` (`listTeams`, `createTeam` → `created | invalid-name | failed`) über `@chronos/api`; `validation_error` mit `field=name` wird auf `required`/`too-long` abgebildet, alles andere ist ein allgemeiner Fehler. `name.ts`: `validateTeamName` trimmt und zählt Unicode-Zeichen (`[...name].length`), `TEAM_NAME_MAX_CHARS = 32` spiegelt den Server, ohne Gleichlauftest (der Server prüft ohnehin erneut).
- `TeamCreateDialog.svelte` (seit #98 Aufruf von `TeamNameDialog.svelte`, die Logik steht dort): `Dialog` mit `<form>` (Submit-Button außerhalb des Formulars über das Attribut `form`), Fokus beim Öffnen per `tick()` auf das Feld, bei Feldfehlern zurück auf das Feld. `maxlength` ist `2 × 32` UTF-16-Einheiten, damit auch 32 Emoji eingebbar sind; die echte Grenze setzt die Prüfung beim Absenden. Während des Speicherns sind Feld und „Abbrechen“ gesperrt, der Button zeigt „Lädt …“ (`aria-busy`). Der Schließen-Knopf des `Dialog` bleibt dabei bedienbar (die Komponente kennt keinen Sperrzustand); das Ergebnis läuft dann ohne Dialog weiter; ein Fehler dieser späten Antwort bleibt ohne Meldung (bewusst). Schlägt das stille Neuladen nach dem Anlegen fehl, zeigt die Seite den Fehlerzustand, obwohl das Team existiert; „Erneut versuchen“ führt zur Liste. Nach „Erneut versuchen“ bekommt die Überschrift den Fokus (der Button verschwindet mit dem Ladezustand).
- Nach dem Anlegen lädt die Liste still neu (kein Ladezustand, sonst würde der Auslöser deaktiviert). Verschwindet der Auslöser (Button des Leerzustands), bekommt der Kopf-Button den Fokus.
- Tests: `e2e/teams.spec.ts` (Zustände, Anlegen gegen den echten Server, 32/33 Zeichen, 32 Zeichen mit Emoji, Serverfehler am Feld und als Meldung, Ladezustand, Escape/Fokus), `e2e/teams-a11y.spec.ts` (axe de/en in allen vier Zuständen und im Dialog, Dunkelmodus, Tastatur, 320 px), `name.test.ts`, `api.test.ts`. Listenzustände werden mit `page.route` auf `team.list` erzeugt; „Anlegen“ läuft gegen den echten Server.
- Das `Dockerfile` (Stage `frontend`) kopiert seit #97 auch `frontend/packages` (`package.json` von `packages/api` vor `npm ci`): Die App importiert `@chronos/api`, die Lockdatei führt es als Workspace; im CI-Job `frontend` fällt das nicht auf, weil dort das ganze Repo liegt. Der Fokus geht beim Schließen per `onclose` explizit an den Auslöser (`event.currentTarget`), weil Safari Buttons beim Klick nicht fokussiert und die native Rückgabe dann ins Leere geht.
- Stolpersteine: Der Playwright-Server braucht `CHRONOS_ENV=test`, sonst gilt Produktion und `team.list` antwortet 401 (der Test-Principal ist dann verboten); das ist jetzt in `playwright.config.ts` gesetzt. `Router` hat eine eigene Live-Region (`role=status`), Rollenabfragen auf `status` brauchen deshalb einen Textfilter. Die Datenbank wächst bei jedem Lauf: Namen in Tests eindeutig wählen (sonst Strict-Mode-Fehler bei wiederholten Läufen). `getByRole("button", { name: "Anlegen" })` trifft auch „Team anlegen“ (Teilstring), im Dialog suchen oder `exact`. Ein 320-px-Test muss den Zustand abwarten, sonst misst er den Ladezustand. `--project chromium <datei>` schlägt fehl, `--project=chromium` verwenden. `npm install --package-lock-only` verändert die Lockdatei über die gewünschte Zeile hinaus (peer-Flags); nur die Zeile von Hand ergänzen.

## Team umbenennen (#98)
- **Aktion je Zeile:** Icon-Button (Stift, `secondary`) mit `aria-label` „Team { $name } umbenennen“ / „Rename team { $name }“ (WCAG 2.5.3, 2.4.6). Der Wireframe S9 nennt nur „Umbenennen“; das Ticket verlangt den Teamnamen im Namen und gilt. Die Zeile selbst ist nicht anklickbar. `data-rename-team="<Kennung>"` am Button dient dem Fokus.
- **Dialog:** `TeamNameDialog.svelte` ist der gemeinsame Dialog (Feld, Prüfung, Sperrzustand, Fehlermeldung; Props `title`, `submitLabel`, `submitIcon`, `initialName`, `failedText`, `notPermittedText`, `save` → `saved | invalid-name | not-permitted | failed`). `TeamCreateDialog` und `TeamRenameDialog` sind dünne Aufrufe darüber. Die Vorbelegung wird beim Öffnen gelesen (`untrack`), eine spätere Änderung der Prop überschreibt die Eingabe nicht. Beschriftung „Speichern“ mit Haken.
- **Fehler im Dialog:** `renameTeam` (`teams/api.ts`) bildet `validation_error`/`field=name` auf den Feldfehler ab, `not_found` auf „nicht Mitglied oder Team gibt es nicht mehr“ (der Server antwortet Nichtmitgliedern und bei unbekanntem Team gleich, #94), alles andere auf den allgemeinen Speicherfehler. Der Dialog bleibt in allen Fällen offen.
- **Statusmeldung:** `Alert` Erfolg (Rolle `status`, mit Schließen) „Team umbenannt“ über der Liste; sie verschwindet beim nächsten Öffnen des Umbenennen-Dialogs. Ob eine eingefügte `role=status`-Region von allen Screenreadern angesagt wird, ist nicht geprüft.
- **Fokus:** Die Liste ist nach Namen sortiert; nach dem Umbenennen ändert sich die Reihenfolge (seit #190 rendert `TeamTree` mit der Kennung als Schlüssel, die Aktion bleibt dann dasselbe Element, `closed()` sucht sie trotzdem über die Kennung). Deshalb wartet der Dialog im Ladezustand auf das stille Neuladen (`onrenamed` liefert ein Promise, das `save` abwartet), und `closed()` sucht die Aktion über die Kennung. Ein erster Entwurf, der nach dem Neuladen fokussierte, scheiterte im Test: Zu dem Zeitpunkt war der Dialog noch offen, der Fokus ging verloren. Schlägt das Neuladen fehl (Fehlerzustand, Auslöser weg), fokussiert `closed()` den Button im Kopf.
- **Tests:** `e2e/teams.spec.ts` (Block „Team umbenennen“, gegen den echten Server und mit `page.route`), `teams-a11y.spec.ts` (axe de/en mit offenem Dialog, Feldfehler, Fehlern und Meldung; Dunkelmodus; Tastatur; 320 px), `api.test.ts`. `e2e/story-team.spec.ts` deckt die Akzeptanzkriterien aus #9 ab und fragt den Verlauf (`history`: Aktion, Objekt, Akteur, Zeitpunkt) über `psql` ab (`e2e/support/db.ts`, `DATABASE_URL` aus der Umgebung; Werte als psql-Variablen). Der Verlauf enthält keine Namen (K-004). Hilfen: `e2e/support/teams.ts` (`uniqueName`, `createTeamViaApi` mit `Origin`-Header, weil schreibende Anfragen ihn verlangen).
- **Bundle:** gesamt 63,01 KB gzip (vorher etwa 56,9).
- **Stolpersteine:** `Button` hat Union-Props (Button oder Link); `onclick={(event) => …}` verliert den Typ von `event`, daher `(event: MouseEvent)`. `toHaveText` der Listenzeilen ignoriert den Icon-Button (kein Textinhalt), die Anlege-Tests blieben unverändert. Lokal braucht der Lauf `DATABASE_URL` (Migrationsrolle) zusätzlich zu `DATABASE_URL_APP`.

## Team-Baum (#190)
- **Daten:** `listTeams` liefert die flache `team.list`-Antwort unverändert (`TeamEntry` mit `parent_team_id` und `member`), auch Unter-Teams ohne Mitgliedschaft; der Filter auf `member` aus #98 ist weg. `lib/teams/tree.ts` (`buildTree`) baut daraus `TeamNode` (`team`, `depth`, `ancestors` als Namen, `children`): Reihenfolge wie vom Server, ein Team, dessen Elternteil nicht in der Liste steht (oder das sich selbst als Elternteil nennt), ist Wurzel. Verknüpfen und Tiefe in zwei Durchgängen, die Listenreihenfolge ist also nicht Voraussetzung.
- **Darstellung:** `TeamTree.svelte` (rekursives `{#snippet}`) rendert verschachtelte `<ul>`/`<li>`; die Zeile ist ein `div` im `li`, Kinder folgen als `ul` darunter (die Verschachtelung nennt Hilfstechnik die Ebene). Die Einrückung steht nur auf der Zeile (`--depth`, Padding `min(depth, --max-depth) × space-6`), nicht auf den `ul`, sonst summiert sie sich. `--max-depth` ist 2 auf Mobil und 6 ab 768 px, gesetzt über `--indent-narrow`/`--indent-wide` aus TS-Konstanten (ein Inline-`--max-depth` würde die Media Query überstimmen). Tiefere Teams zeigen eine Pfadzeile („… › Oberteam › Oberteam“, die letzten zwei Namen, auch auf Mobil, wo der Wireframe meist nur das direkte Oberteam zeigt; bewusste Vereinfachung. Nicht `aria-hidden`: Die Verschachtelung nennt Hilfstechnik nur die Ebene, nicht die Namen der Oberteams); sie ist ab Tablet für Ebenen bis 6 verborgen (`narrow-only`).
- **Zeile:** Mobil Name oben, darunter Badge „Nicht Mitglied“ (links) oder Umbenennen (rechts); ab Tablet nebeneinander. Mitglied: Icon-Button Stift mit `data-rename-team`, Name nennt das Team (wie #98). Nicht Mitglied: `Badge` neutral mit dem Schlüssel `team-tree-not-member`, keine Aktion. Der Fokus nach dem Umbenennen läuft weiter über die Kennung (die Reihenfolge kann sich ändern). Leer-, Lade-, Fehlerzustand und der Dialog „Team anlegen“ (legt weiter Wurzeln an) sind unverändert.
- **Nicht umgesetzt (kein „Fertig, wenn“, kein Ticket):** Ein-/Ausklappen und die senkrechten Führungslinien aus dem Wireframe S10, „Unter-Team anlegen“ (#191). Löschen kam mit #196 (nächster Abschnitt).
- **Tests:** `tree.test.ts` (sechs Ebenen, Reihenfolge, Waise, Kind vor Elternteil), `e2e/teams.spec.ts` (Block „Team-Baum“: echter Server mit `team.create` und `parent_team_id`, Mocks für Nichtmitglieder, Einrückungsgrenze 320/1280 px), `e2e/teams-a11y.spec.ts` (axe de/en auf 320/768/1280, Dunkelmodus, Tastatur, 320 px mit sechs Ebenen und 32-Zeichen-Namen). Helfer in `e2e/support/teams.ts` (`entry`, `chain`, `treeOutline`, `createTeamViaApi` mit `parentId`). Der Server sortiert Geschwister nach Name: Tests mit Zufallsnamen müssen die Reihenfolge über Anfangsbuchstaben festlegen.
- **Lokaler Playwright-Lauf ohne Compose:** eigener Container (`postgres:19` mit `tools/db/init-roles.sql` als `10-init-roles.sql`, anderer Host-Port, um die Datenbank anderer Worktrees nicht zu teilen), `SQLX_OFFLINE=true cargo run -p chronos -- migrate`, danach `npx playwright test`. Der vollständige Lauf (Projekt `components`) braucht vorher `npm run preview:build`, sonst läuft der Vorschau-Server in den Timeout.

## Team löschen (#196)
Wireframe `designs/wireframes/S12-team-loeschen.*`, Server: `team.delete_preview` (#194), `team.delete` (#195), Dialog: [`Dialog` mit `stackedActions`](#dialog-gestapelte-aktionen-und-busy-211).
- **Client:** `previewTeamDeletion` → `previewed { team, subTeams } | not-permitted | failed`, `deleteTeam` → `deleted { deletedTeams } | not-permitted | failed`; `not_found` ist „nicht erlaubt“ (Nichtmitglied, unbekannt, schon gelöscht sind für den Server gleich).
- **Aktion:** Icon-Button `Trash2` (secondary) rechts neben „Umbenennen“ in Zeilen mit `member`, `aria-label` „Team „X“ löschen“ (mit Anführungszeichen wie im Wireframe, anders als „Team X umbenennen“), `data-delete-team="<Kennung>"`.
- **Dialog:** `TeamDeleteDialog.svelte`, Zustände als `$state`-Union `counting | count-failed | ready | deleting | denied` (Löschfehler ist `ready` mit `deleteFailed`). Titel „Team „X“ löschen?“ mit dem Namen der Zeile. Ohne Unter-Teams der kurze Text und „Team löschen“, sonst Text mit Fluent-Mehrzahl (`$count`), Zeile „Unter-Teams n“ (`dl`) und Gefahr-Button „Team und n Unter-Teams löschen“. Beim Öffnen und nach jedem Zustandswechsel mit verlorenem Fokus liegt der Fokus auf „Abbrechen“ (`id` aus `$props.id()`); kein `<form>`, Enter bestätigt nie von selbst. Während `counting`/`count-failed` ist der Gefahr-Button gesperrt. `denied` zeigt nur Warnung und „Schließen“ (derselbe Schlüssel `dialog-close`, es gibt dann zwei Buttons „Schließen“) und ruft `onunavailable`; die Seite lädt den Baum still neu. Antworten gehören zu einem Öffnen (`session`-Zähler, Schließen und „Erneut versuchen“ machen frühere ungültig); Gegenprobe: ohne die Prüfung scheitert der Test „späte Antwort“.
- **Seite:** `+page.svelte` hält jetzt `notice: "renamed" | "deleted"` statt `renamedNotice` und zeigt es über Liste, Leer- und Fehlerzustand (nicht im Ladezustand). Nach Erfolg lädt der Baum still, der Dialog bleibt bis dahin im Löschzustand. Fokus: Löschen-Aktion des nächsten Teams (Reihenfolge der `[data-delete-team]` beim Öffnen gemerkt, gelöschte Unter-Teams und Zeilen ohne Aktion fallen weg), sonst des vorherigen, sonst Überschrift. Fehlt der Auslöser beim Schließen (Team schon gelöscht), geht der Fokus ebenfalls an die Überschrift; beim Umbenennen und Anlegen bleibt der Rückfall der Button im Kopf.
- **Bewusst nicht umgesetzt:** Hinweis „30 Tage wiederherstellbar“ (Wireframe-Variante, keine Freigabe des Product Owners; Schlüssel `team-delete-restorable` fehlt), Zeile „Termine“ (#197), Griff und Wischgeste des Bottom Sheets.
- **Abweichung vom Wireframe:** Der Wireframe lässt den Fokus nach dem Löschen auf die Überschrift gehen, das Ticket verlangt das nächste Element der Liste; das Ticket gilt (im PR benannt). Das Neuladen bei „nicht verfügbar“ zeigt keinen Ladezustand (still).
- **Bekannte Lücke:** Die Zahl stammt aus der Zählung beim Öffnen; legt jemand bis zur Bestätigung ein weiteres Unter-Team an, löscht der Server es mit (`deleted_teams` wird nicht verglichen). Möglicher Folge-Task.
- **Tests:** `api.test.ts`; `e2e/teams.spec.ts` (Block „Team löschen“, 20 Fälle, `fakeDeletion` als Server im Kleinen mit `page.route`, ein Fall gegen den echten Server); `e2e/story-team-delete.spec.ts` (Story #12: Abbrechen, `deleted_at`, eine `deletion_group_id`, Verlauf je Team mit gemeinsamer `correlation_id` per `psql`, Zustände auf 320 px); `e2e/teams-a11y.spec.ts` (axe de/en in allen acht Dialogzuständen, drei Breiten, Dunkelmodus, Tastatur, 320 px mit 32-Zeichen-Namen). Die Tastaturtests der Zeilen kennen jetzt zwei Tabstopps je Zeile.
- **Stolpersteine:** Playwright hat `reuseExistingServer`: Läuft in einem anderen Worktree schon ein Server auf Port 4318, testet man dessen Build (Symptom: Buttons fehlen, Dutzende Tests scheitern zufällig); vor dem Lauf `ss -ltn | grep 4318` prüfen. Fluent-Auswahl (`[one]`/`*[other]`) braucht Varianten auf eigenen Zeilen. Ein Mock mit `route.fallback()` nach dem Warten (`gate`) lässt die Anfrage zum Server im Kleinen durch; ein früher registrierter Mock sieht sie nicht, wenn ein später registrierter sie beantwortet.

## Anmelden, Abmelden, Weiterleitung (#161)
Server-Seite: [Anmeldung im Web](anmeldung-und-sitzung-web.md). Wireframe `designs/wireframes/S29-anmelden.*`.
- **API-Paket:** `getSession()` (`src/session.ts`, `GET /api/v1/session` → `{authenticated}`, Fehler wie `call`) und `setUnauthenticatedHandler(fn)` in `client.ts`: `call` ruft den Handler bei Code `unauthenticated` auf und wirft trotzdem. Das Paket bleibt ohne Svelte und ohne `window` (V-1); die Weiterleitung gehört der App.
- **Logik der App:** `lib/auth.ts` (reine Funktionen: `loginUrl`, `returnPath` ohne `login`-Parameter, Anmeldeversuch und Abmeldehinweis im `sessionStorage`, jeder Zugriff in `try/catch`), `lib/session-controller.ts` (`createSessionController(env)` mit austauschbarem Speicher, Zeit, Adresse, Navigation; Vitest ohne Browser), `lib/session.svelte.ts` (Runen-Zustand `session.status` = `loading|signed-out|signed-in|redirecting|ended`, Alias `#lib/session`).
- **Schleifenschutz:** Ein Anmeldeversuch (Klick auf „Anmelden“/„Erneut anmelden“ oder die 401-Weiterleitung) wird 10 Minuten gemerkt (= Lebensdauer des Anmeldezustands-Cookies); wird er erst beim Laden mit authentifizierter Sitzung gelöscht. Ein 401 innerhalb dieser Zeit führt zu `ended` („Du wurdest abgemeldet.“ mit „Erneut anmelden“), sonst zur einen Weiterleitung. Lässt sich der Versuch nicht merken (Speicher gesperrt), wird nicht weitergeleitet. Nach „Abmelden“ merkt das Formular (`onsubmit`) einen Hinweis, damit die Startseite nach der Rückkehr „Sitzung beendet“ zeigt; der Server leitet nur nach `/` zurück.
- **Oberfläche:** `lib/shell/AuthShell.svelte` im Wurzel-Layout (registriert den Handler beim Erzeugen, nicht in `onMount`: Kind-`onMount` läuft vor dem der Hülle), `AppBar.svelte` (Menüleiste; Menü als Disclosure-Muster mit `aria-expanded`, Escape gibt den Fokus zurück, Klick außerhalb schließt, bewusst kein `focusout`, sonst schließt Safari das Menü vor dem Klick), `RedirectingView`, `EndedView`. `<svelte:head>` darf nicht in einem Block stehen, daher eigene Komponenten. Startseite `+page.svelte`: `?login=failed|denied` als Alert (Gefahr/Warnung) mit Fokus und „Erneut anmelden“. „Abmelden“ ist ein `<form method="post" action="/auth/logout">` (der Browser setzt `Origin`).
- **`Button` mit `href`** rendert einen Link im Button-Stil; `Alert` hat `bind:ref` und `tabindex="-1"` für den Fokus. Beim einfachen Klick auf „Anmelden“ wechselt der Zustand erst per `setTimeout(0)` auf „Weiterleitung“, damit der Link nicht noch im Klick aus dem DOM verschwindet.
- **Seitenränder** (`main`) folgen dem Wireframe: oben `space.8`/`space.12`, seitlich `space.4`/`space.8`/`space.12` je Breite.
- **Tests:** Vitest (`auth.test.ts`, `session-controller.test.ts`, `Button.test.ts`, `packages/api/test/session.test.ts`); Playwright `e2e/auth.spec.ts` (echter Web-Prozess, `page.route` für Sitzung und `/auth/*`; Zustände je de/en mit axe und bei 320 px, Tastatur, Zielgröße) und `e2e/components/session.spec.ts` (Projekt `components`). Das 401-Verhalten braucht einen Operationsaufruf, den es im Produktionsbuild noch nicht gibt: `preview/session.html` (nur Vorschau-Build, zweiter Eintrag in `vite.preview.config.ts`) bindet die echte Hülle ein und ruft `team.list`; die Tests beantworten das mit 401.
- **Stolpersteine:** Eine angehaltene Navigation (Route nie beantwortet) blockiert `page.evaluate` und Locators; deshalb beantwortet der Test `/auth/login` mit 204, dann bleibt das Dokument stehen. Nach `goto` erst auf die Menüleiste warten, bevor Tab gedrückt wird (Sitzung kommt asynchron). `npm install` normalisiert `package-lock.json` (`peer`-Flags); für `@chronos/api` als Abhängigkeit der App wurde nur die eine Zeile von Hand ergänzt. Das Dockerfile kopiert jetzt `frontend/packages` (die App importiert das Paket als TypeScript-Quelle). Gegenproben: fehlender en-Text → Katalogtest scheitert; ohne Schleifenschutz scheitert „bei erneutem 401“.

## Dialog: gestapelte Aktionen und `busy` (#211)
- **`stackedActions`** (Standard `false`; ohne sie bleibt der Dialog unverändert): Statt `actions` übergibt der Aufrufer die Snippets `primaryAction` und `secondaryAction` (die Typen erzwingen das als Vereinigung). Unter 768 px stehen sie untereinander in voller Breite (`space.2` Abstand), Haupt-Aktion oben, der Button-Text bricht um (`.stacked :global(.button)` im `Dialog`, `Button` selbst ist unverändert). Ab 768 px nebeneinander, rechtsbündig, erst Abbrechen, dann Haupt-Aktion.
- **Fokusreihenfolge:** `flex-direction: column-reverse` ändert die Fokusreihenfolge nicht (WCAG 2.4.3). Deshalb gibt der Dialog die Snippets je Breite in der passenden DOM-Reihenfolge aus, gesteuert von `MediaQuery("min-width: 768px", false)` aus `svelte/reactivity` (ein Wechsel der Breite bei offenem Dialog stellt um; ohne Browser gilt Mobil). Die Zahl 768 steht an zwei Stellen (Media Query im CSS und `MediaQuery`).
- **`busy`:** sperrt nur den Schließen-Knopf (`bg.muted`, `text.muted`, `border.default`) und verhindert Escape (`cancel` mit `preventDefault`). Abbrechen und Haupt-Aktion deaktiviert der Aufrufer selbst (`loading`, `disabled`). Stolperstein: Chromium schließt beim **zweiten** Escape ohne Zwischenaktion trotz `preventDefault` und ohne `cancel`; `handleClose` öffnet den Dialog deshalb mit `showModal()` wieder, solange `busy` und `open` noch gesetzt sind (ein Schließen durch den Aufrufer setzt `open` vorher auf `false`).
- **Vorschau:** Abschnitt „Gestapelte Aktionen“ mit den Auslösern „Gestapelte Aktionen öffnen“ (Text „Team und 3 Unter-Teams löschen“ bricht um) und „Gestapelte Aktionen laden öffnen“ (Haupt-Aktion „Lädt …“). Die Auslöser dürfen nicht „Dialog öffnen“ enthalten (Teilstring-Locator in älteren Tests).
- **Tests:** `e2e/components/dialog.spec.ts` (Layout 320/768/1280, Tab-Reihenfolge je Breite und beim Wechsel, `busy` mit mehrfachem Escape), axe-Matrix mit beiden geöffneten Dialogen in `preview.spec.ts`. Der Tab-Test der Vorschau zählt nur noch sichtbare Bedienelemente, sonst laufen die Tab-Schritte durch die Bedienelemente geschlossener Dialoge im Kreis. Die Buttons sind 42 px hoch (Zeilenhöhe 24 + 2 × `space.2` + Rand), `min-height` 40 greift erst darunter.
- Nicht enthalten: Griff und Wischgeste des Bottom Sheets (eigenes Ticket, falls gewünscht).

## Stolpersteine
- **SvelteKit 3 statt 2:** Das Ticket nannte „kit 2“; alle 2.x-Versionen haben offene High-Advisories in `npm audit` (Fix nur in 3.x). Deshalb `@sveltejs/kit` 3.4.1, `adapter-static` 4.0.1, `typescript` 6.0.3 (Kit 3 verlangt TS 6), `vite` 8. Kit 3: keine `svelte.config.js` mehr (Konfiguration im `sveltekit(...)`-Plugin in `vite.config.ts`), `$lib` entfernt (Ersatz `#lib/…` über `imports` in `app/package.json`), `tsconfig` erbt von `$app/tsconfig`.
- `frontend/app/node_modules/` entsteht (von Kit erzeugtes `$app`) und ist gitignoriert.
- Postgres-Tests im Agenten-Setup: siehe `code/datenbank-und-migrationen.md` (Socket-Workaround); die `query!`-Makros brauchen eine migrierte Datenbank (`chronos migrate`) oder `SQLX_OFFLINE=true`.
