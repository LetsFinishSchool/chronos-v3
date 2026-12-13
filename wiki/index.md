# Wiki-Index

Agenten: zuerst hier lesen. Eine Zeile pro Seite, nach Typ gruppiert. Pflichtpflege bei jedem Ingest.

## Konzepte
- [E-002 Spike: Lehren](concepts/e-002-spike-ergebnisse.md): Lehren für künftige Agentenläufe (Ergebnisse in ADR-004)
- [C4-Diagramme zu arc42](concepts/c4-diagramme-arc42.md): Excalidraw-Diagramme (Kontext, Container, Komponenten, Laufzeit, Verteilung) in `docs/arc42/diagramme/` (Generator in `docs/arc42/diagramme/generator/`), Lücken der Zeichnung
- [Designentwurf zwei Richtungen](concepts/designentwurf.md): Ticket 210, Prototypen A „Lagerfeuer“ (vom PO gewählt, 2026-12-13; Folge-Tasks #220–#229) und B „Kompass“ in `designs/entwurf/`, Ausblick Termine in A, Werkzeuge (Tokens, Kontrast, Prüfung, Logos), Stolpersteine (`file://`, Screenshots mit festen Leisten, Lucide-Alias)
- [Farb- und Token-System](concepts/farb-und-token-system.md): Purple-Schema, Textstile, Schatten, Verläufe; WCAG-AA-Anpassungen und Prüfstand; Datei `designs/tokens/tokens.json` (kein Figma-Export im Repo)
- [Worktrees: .env und .envrc übernehmen](concepts/worktree-dateien-uebernehmen.md): herdr kopiert keine gitignorierten Dateien; Hook `.githooks/post-checkout` liest `.worktreekeep`
- [Symbolsatz (Lucide)](concepts/symbolsatz.md): Entscheidung PO 2026-12-04, `size.icon-sm|md|lg`, Symbolfarben nur über `text.*` (Tokentest-Regel), Symbolliste, `icons.py` für Wireframes (#167), `trash-2` seit #185
- [req42-Backlog und GitHub-Issues](concepts/req42-anforderung-vs-feature-und-tickets.md): FA/F-Unterschied, Überführung in 91 Issues, Anpassungen, Stolpersteine
- [sqlx und das rsa-Advisory](concepts/sqlx-und-rsa-advisory.md): sqlx 0.8 bringt `rsa` in die Lockdatei, 0.9.1 nicht; Entscheidung für 0.9 in #100
- [Crate-Zuschnitt (Diagramm)](diagramme/crate-zuschnitt.excalidraw): acht Crates (mit `chronos-i18n`) mit erlaubten und verbotenen Kanten zu `docs/arc42/05-bausteine/02-crate-zuschnitt.md` (Excalidraw, SVG-Vorschau, Skript `crate-zuschnitt.py`)

## Code
- [Cargo-Workspace und Architekturtest](code/cargo-workspace.md): Aufbau des Workspace (acht Crates seit #150), Binary `chronos` (`serve` mit axum, `/healthz`, Graceful Shutdown seit #113), Architekturtest mit Positivliste, Stolperstellen (Exit-Code 2 gehört clap, 69 seit #102 nicht mehr vergeben; Zyklen über Dev-Abhängigkeiten; ungenutzte Abhängigkeiten ab Cargo 1.100), Prüfbefehle
- [CI und Lieferkettenprüfung](code/ci-und-lieferkette.md): Workflow mit vier Jobs, `deny.toml`, Ablaufskript, Dependabot, Stolpersteine
- [Übersetzungen im Server](code/uebersetzungen-server.md): Crate `chronos-i18n` (Fluent, `Catalog`, Rückfall `de`, Paritätstest), `person.language`, Pflegestand der Fluent-Bibliotheken, Stolpersteine (#150)
- [Frontend-Gerüst](code/frontend.md): Svelte 5 + SvelteKit 3 (statt 2 wegen Advisories), `t()`-Katalog, Auslieferung durch `crates/web`, `CHRONOS_FRONTEND_DIR`, Stolpersteine (#103); Router-Wrapper, Playwright, axe-Baustein, CI-Job `frontend`, Bundle-Größe (#116); Vitest und Tokentest (#106); API-Paket `@chronos/api` mit Schema-Generator und `call` (#117), `ApiError` mit `params`/`correlationId` und Drifttest der Fehlercodes (#142); Fluent-Kataloge, reaktives `t()`, Schlüsseltyp (#47); `tokens.css` und `tokens:css` (#120); Basiskomponenten, Vorschau-Build und Projekt `components` (#121); Eingabefelder und Dialog, `aria-invalid` bei Radios, Stolpersteine (#122); Lucide und Komponente `Icon` (#168); Anmelden/Abmelden, Menüleiste, Schleifenschutz bei 401, `getSession()` (#161); Teamliste und Dialog „Team anlegen“ unter `/teams`, Client-Schicht, Playwright-Server mit `CHRONOS_ENV=test` (#97); Team umbenennen mit gemeinsamem `TeamNameDialog`, Fokus über die Kennung, Verlaufsprüfung per `psql` im E2E-Test (#98)
- [Worker und Outbox-Abarbeitung](code/worker-and-outbox.md): Aufteilung core/worker/chronos, Cursor und Chargenbegriff, Stopp, Konfiguration, Logging, Tests und Stolpersteine (#102)
- [Datenbankanbindung und Migrationen](code/datenbank-und-migrationen.md): Pool und Schemaprüfung in `core::db`, `chronos migrate`, Rollen, Exit-Code 75, Tests, Stolpersteine (Healthcheck, Lizenz, rootless Docker)
- [Wireframe-Generator und Prüfung](code/wireframes.md): `wirelib.py`, Story-Skripte, `check.py`; Token in `{…}`, Rahmen als Excalidraw-`frame`, Stolpersteine (`-I`, Raute als Hex), S103-Entscheidung, S105 Basiskomponenten (fehlende Tokens, Pen-Stolperstein), S9 Team anlegen/umbenennen (Wiederverwendung von S105, dort ergänzt: Icon-Button, Bottom Sheet), S29 Anmelden (#155, Zeilenhöhe, Menüleiste als S105-Komponente); Regel „Fehlende Komponenten“: Wireframe-Task legt sie in S105 an, PR begründet (2026-12-11); S10 Unter-Teams-Baum (#129, mittiger Inhalt, Ein-/Ausklappen, Führungslinien, begrenzte Einrückung mit Pfadzeile, Platz für Löschen, „Nicht Mitglied“); S12 Team löschen (#185: Löschen-Aktion per S10-Override, Bestätigungsdialog, neue S105-Komponente „Bottom Sheet mit gestapelten Aktionen“)
- [Teams und Mitgliedschaften](code/teams-und-mitgliedschaften.md): Tabellen `team`/`membership`, Namensregel per `char_length`, Modul `chronos_domain::teams`, Operation `team.create` mit Fehlercode `validation_error` (#93), `team.rename` mit Mitgliedschaftsprüfung in `run` (#94), `team.list` mit Scope `Public` und `teams_of` (#95), Löschzustand mit `delete_team_tree` und Filter in allen Abfragen (#33), Tests, lokaler Lauf (#92)
- [Sitzungs- und Kontospeicher](code/sitzungen-und-konten.md): Tabelle `session`, `SessionStore`, Token nur als Hash, AES-256-GCM mit Schlüsselkennung, `RefreshClaim` mit `SKIP LOCKED`, `find_or_create_by_subject`, Zeit als Mikrosekunden, Abweichung `mark_failed` (#156)
- [Operationsrahmen (Minimalstand)](code/operationsrahmen.md): `Frame`, `Operation`, `Context`, Geltungsbereich, Probelauf, Test-Principal, Akteur-Art Regel mit `Scope::Rule` und fester Zeile (#192), Tabellen `person`/`history`/`outbox` (Verlauf ohne Vorher-Zustand seit #173), `chronos schema` (#117), Tests, Stolpersteine, Messwerte
- [HTTP-Endpunkt für Operationen](code/http-endpunkt-operationen.md): `POST /api/v1/operations/{name}`, Fehlerformat und Statusabbildung, Korrelations-ID vom Server, Test-Principal über `CHRONOS_ENV` (#96)
- [Anmeldung, Abmeldung und Sitzung im Web](code/anmeldung-und-sitzung-web.md): `/auth/login|callback|logout`, `/api/v1/session`, Cookies, Principal-Quelle, Origin-Prüfung, Konfiguration (`CHRONOS_SESSION_KEYS` u. a.), Testmodus, Stolpersteine (#158); `/auth/backchannel-logout` ohne Origin-Prüfung, Antwortcodes (#160)
- [Image, Helm-Chart und Deployment](code/image-und-deployment.md): Dockerfile, Chart `deploy/helm/chronos`, Migrationsjob (Hook nur bei Upgrade), TLS über cert-manager (#144), Anmeldung: `oidc`-Werte und von Hand anzulegendes Secret `chronos-oidc` (#162), Limits, CI-Jobs `chart`/`image`/`deploy`, offene Prüfungen

- [Identity-Adapter](code/identity-adapter.md): OIDC-Client (ring + reqwest, kein openidconnect), Mock-Dienst `test-support`, Fehlerabbildung, Stolpersteine (#157)
- [Sitzungs-Heartbeat im Worker](code/session-heartbeat.md): `refresh_next`/`run_heartbeat`, Wartezeiten aus der Zeit seit `refresh_failed_since`, Stopp mit Gnadenfrist, Alarm, Konfiguration (Annahme, mit #158 abzugleichen), Tests (#159)

## Lektionen
- [Wissen nur im Wiki](lessons/wissen-nur-im-wiki.md): Kein Agenten-Gedächtnis, alles projektgebunden im Wiki

## Vorschläge an `docs/`
- [K-012 nach dem Designentwurf](proposals/2026-12-12-designentwurf-k-012.md): Layoutmaße, Bewegung, neue Flächen, aktiver Navigationspunkt, Tokentest-Regeln, Symbole, App-Rahmen als S105-Komponente (angenommen für A, Übernahme in #220)
- [Symbol trash-2 in K-012](proposals/2026-12-12-symbol-trash-2.md): Papierkorb für „Löschen“ in die Symboltabelle von K-012 aufnehmen (offen)
- [Symbolsatz Lucide](proposals/2026-12-04-symbolsatz-lucide.md): angenommen und in `docs/` umgesetzt: K-012 um Symbolsatz, Größen, Farbregeln und Regel 8 ergänzt
- [Gefahr-Button im Dunkelmodus](proposals/2026-12-04-gefahr-button-dunkel.md): `status.danger` mit `text.on-brand` verfehlt dunkel den Kontrast; angenommen: neues Token `bg.danger`, umgesetzt in #121
- [Operationsnamen englisch](proposals/2026-11-27-operationsnamen-englisch.md): angenommen und in `docs/` umgesetzt: `area.verb` statt `bereich.verb`
- [Image und Deployment-Form](proposals/2026-11-24-image-und-deployment-widerspruch.md): Kapitel 7 (kustomize) gegen ADR-011 (Helm-Hook); angenommen und in `docs/` umgesetzt: ein Image, Helm statt kustomize
- [Hell/Dunkel nur System](proposals/2026-11-27-hell-dunkel-nur-system.md): K-012 „manuelle Umschaltung offen“ → nur `prefers-color-scheme`, kein Schalter; angenommen und in `docs/` umgesetzt
- [Vitest für Frontend-Unit-Tests](proposals/2026-11-27-vitest-fuer-frontend-unit-tests.md): ADR-009 Ebene 1 um Vitest im Frontend ergänzen; erster Fall Tokentest #106; angenommen und in `docs/` umgesetzt
- [Breakpoints und Textbreite](proposals/2026-11-27-breakpoints-und-textbreite.md): angenommen und in K-012 umgesetzt: `breakpoint.tablet`/`desktop` und `size.text-max`
- [Code-Namen im Glossar](proposals/2026-11-27-code-namen-im-glossar.md): englische Code-Namen für Verlauf, Akteur, Ereignis u. a.; Ticket #101 nannte deutsche Namen; abgelehnt als veraltet (Vorher-Zustand entfällt, #173)
- [Outbox-Abarbeitung liegt in core](proposals/2026-11-27-outbox-processing-in-core.md): Kapitel 5 nennt sie beim Worker, ADR-009 erlaubt `sqlx` dort nicht (offen)
- [Story-Freigabe durch Merge](proposals/2026-12-08-story-freigabe-durch-merge.md): Merge des Wireframe-PRs gilt als PO-Bestätigung der Story (DoR Punkt 8); angenommen und in `docs/` umgesetzt
- [Entscheidungen Abhängigkeitsprüfung RM-001](proposals/2026-11-27-entscheidungen-abhaengigkeitspruefung.md): Backup-Anbieter, Geräteabos verwerfen, Nachrichten-Zuschnitt, Externe ohne Konto, Termin löschen (offen)
