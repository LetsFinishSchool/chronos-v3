---
title: Operationsrahmen (Minimalstand)
type: code
description: "`Frame`, `Operation`, `Context`, Geltungsbereiche, Probelauf, Verlauf und Outbox-Tabellen sowie `chronos schema`."
sources:
  - issue:#411
  - issue:#101
  - issue:#117
  - issue:#173
  - issue:#96
  - issue:#192
  - issue:#317
  - issue:#34
  - crates/core/src/error.rs
  - docs/arc42/09-entscheidungen/ADR-005-operationsschicht.md
  - docs/arc42/08-konzepte/K-006-operationsschicht-und-assistent.md
  - docs/arc42/05-bausteine/02-crate-zuschnitt.md
  - crates/core/src/frame.rs
  - crates/core/src/actor.rs
  - crates/core/src/scope.rs
  - crates/core/src/operation.rs
  - crates/core/src/context.rs
  - crates/chronos/tests/operationsrahmen/main.rs
  - crates/chronos/tests/architecture.rs
confidence: hoch
last-verified: 2026-12-24
---

# Operationsrahmen (Minimalstand)

Verbindlich ist ADR-005 (V2: der Rahmen trägt den Querschnitt). Diese Seite ist die Landkarte des Codes in `crates/core` (Stand #101, Akteur-Art Regel seit #192).

## Bausteine
- **`Operation`** (Trait, `operation.rs`): `NAME` (`bereich.verb`), `DESCRIPTION` (Englisch), `MODE` (`Read`/`Write`), `Params`/`Output` mit Schema, `scope(&params)`, `run(ctx, params)`. Registrierung mit `register_operation!(Typ)` (über `inventory`, `Registration::of::<O>()` ist `const fn`).
- **`Frame`** (`frame.rs`): `execute(principal, name, params, correlation_id, Run::Apply | Run::DryRun)`. Reihenfolge: Operation suchen → Geltungsbereich prüfen (**vor** dem ersten Datenbankzugriff) → Transaktion (lesend `SET TRANSACTION READ ONLY`) → `run` → bei `Apply`: Verlauf und Outbox schreiben, committen; bei `DryRun`: zurückrollen. Jeder Fehler vor dem Commit rollt alles zurück (Drop der Transaktion).
- **`Context`** (`context.rs`): Konstruktor `pub(crate)`, ein `compile_fail,E0624`-Doctest belegt, dass Fremdcode ihn nicht bauen kann. Gibt `db()` (`&mut PgConnection` der Transaktion), `record_change`, `emit`. In lesenden Operationen liefern `record_change`/`emit` `read_only`.
- **Akteure:** `Principal` (private Felder, Konstruktoren `person`/`guest` nur `pub(crate)`: sonst könnte beliebiger Code Akteure erzeugen und die Sperre des Test-Principals umgehen; `compile_fail`-Doctest belegt es), `ActorKind`, `PersonId`. Tabelle `person (id, kind, created_at)`, `kind` ist `person`, `guest` oder `rule`.
- **Geltungsbereich:** `Scope::{Public, Authenticated, Person(id), Rule}` (Regel: siehe unten). Eine Ablehnung ist `ErrorCode::NotFound`, also **dasselbe** wie ein fehlendes Objekt (Test `out_of_scope_looks_like_a_missing_object`).
- **Fehler:** `Error { code, params }`, nur Codes (`not_found`, `unauthenticated`, `unknown_route`, `method_not_allowed`, `payload_too_large` (diese vier nur vom Web-Prozess, #96), `unknown_operation`, `invalid_params`, `validation_error`, `read_only`, `test_principal_forbidden`, `database` mit `sqlstate`, `internal` für Fehler im Rahmen selbst). `From<sqlx::Error>` bildet SQLSTATE `25006` auf `read_only` ab.
- **Schemaquelle:** gekapselt in `chronos_core::schema` (Re-Export von `schemars`). Fachcode leitet mit `#[schemars(crate = "chronos_core::schema::schemars")]` ab. `schemars` gegen `utoipa` ist weiter offen (E-005a, Product Owner).
- **Test-Principal:** `Frame::test_principal()` und `Frame::test_actor(kind)` (weitere Akteure, etwa Fremde oder Gäste, für Tests) legen die Person mit fester Kennung (`Uuid::from_u128(1)`) an. `Environment::Production` lehnt ab (`test_principal_forbidden`). `Environment::from_env()` liest `CHRONOS_ENV`; **ohne Angabe gilt Produktion**, unbekannte Werte sind ein Fehler. `serve` verdrahtet es seit #96 (siehe [HTTP-Endpunkt](http-endpunkt-operationen.md)), `worker` noch nicht.
- **Tabellen** (Migration `20261125010000_operation_frame.sql`, alle Namen englisch nach `docs/README.md` Regel 4): `person`, `history` (`actor`, `occurred_at`, `action`, `object_kind`, `object_id`, `correlation_id`, `bundle_id`; ohne Vorher-Zustand, die Spalte `previous_state` entfiel mit Migration `20261206000000_history_drop_previous_state.sql`, K-004), `outbox` (`event`, `payload`, `actor`, `correlation_id`, `created_at`, `processed_at`). `history` und `outbox` haben einen Fremdschlüssel auf `person`: Ein Akteur ohne Zeile lässt den Aufruf scheitern und alles zurückrollen.

## Akteur-Art Regel (#192)
Hintergrundarbeit des Workers (etwa das Bereinigen gelöschter Objekte, #193) läuft als Operation unter dem Akteur „Regel“, nicht am Rahmen vorbei (Crate-Zuschnitt, K-004).
- **Eine feste Zeile:** Migration `20261212010000_person_kind_rule.sql` erweitert `person_kind_check` um `'rule'` und legt die Zeile `00000000-0000-0000-0000-000000000002` an; dieselbe Kennung steht als `RULE_ID` in `actor.rs`. **Nicht `…0001`:** das ist `TEST_PRINCIPAL_ID` (eine Person); `insert_person` mit `ON CONFLICT DO NOTHING` ließe sonst den Test-Principal als `rule` stehen.
- **`Frame::rule_principal()`** ist öffentlich und in jeder Umgebung nutzbar (kein Datenbankzugriff, die Zeile kommt aus der Migration). `Principal::rule()` bleibt `pub(crate)` (`compile_fail`-Doctest). `test_actor(ActorKind::Rule)` liefert denselben festen Principal, nie einen zweiten.
- **`Scope::Rule`** lässt nur die Regel zu. `Public` lässt sie auch zu, `Authenticated` und `Person(id)` lehnen sie ab; `Person(id)` lehnt die Regel auch dann ab, wenn jemand ihre eigene Kennung als `PersonId` angibt. Über HTTP ist eine solche Operation nie ausführbar: Dort gibt es nur Personen (Sitzung oder Test-Principal), die Ablehnung ist `not_found` (404), ohne Anmeldung 401.
- **Tests:** `Scope`-Unit-Tests in `scope.rs`, im Rahmen-Testbinary `rule_*` mit der Beispieloperation `notes.purge` (`Scope::Rule`, löscht alle Beispielnotizen). Der Snapshot enthält sie; `chronos schema` kennt sie nicht (Beispieloperationen sind nur im Testbinary registriert).
- **Stolperstein:** Die Zeile der Regel ist immer da. Tests, die `person`-Zeilen zählen, schließen sie aus (`WHERE kind <> 'rule'`); `count(*) FROM person` ist nie 0.

## Betreiber (#317)
Der Betreiber sieht später die Kosten (F-018); hier nur der Rahmen.
- **`Principal::is_operator()`:** privates Feld `operator: bool`, Standard `false`. `Principal::operator(id)` ist `pub(crate)` (wie `person`; `compile_fail,E0624`-Doctest). Das Merkmal gibt es nur bei `ActorKind::Person`; `guest` und `rule` setzen es nie. Der Login-Pfad (#320) liest die Keycloak-Rolle und nutzt denselben Weg.
- **`Scope::Operator`** lässt nur `ActorKind::Person` mit Merkmal zu. Ablehnung ist `not_found`. Ein Betreiber bleibt Person: `Authenticated` und `Person(eigene id)` lassen ihn zu, `Rule` nicht.
- **`Frame::test_operator()`:** wie `test_principal` in Produktion `test_principal_forbidden`; feste Kennung `Uuid::from_u128(3)` (`…0001` Test-Principal, `…0002` Regel), die `person`-Zeile entsteht erst auf Abruf, `person`-Zähltests sind unberührt.
- **Tests:** Unit-Tests in `scope.rs`; im Rahmen-Testbinary die Beispieloperation `notes.count` (lesend, `Scope::Operator`, im Snapshot) mit `operator_scope_answers_operators_and_hides_the_rest`.

## Änderungsverlauf-Mechanismus (#34)
- **`Change.bundle_id: Option<Uuid>`:** `Frame` schreibt es in `history.bundle_id`. Alle Einträge mit derselben ID gehören zu einer Handlung. Gesetzt nur von `team.delete` (je gelöschtem Team die Gruppenkennung des Aufrufs, alle Einträge gleich) und `appointment.delete` (Gruppenkennung des Termins), das ist dieselbe Kennung wie `deletion_group_id` in `team`/`appointment`. Alle übrigen Operationen schreiben `None`. Nutzer: `deletion.list` und Wiederherstellung (Story #35).
- **Indizes** (Migration `20261223000003_history_indexes.sql`): `history_object_idx (object_kind, object_id, id)` und Teilindex `history_bundle_idx (bundle_id) WHERE bundle_id IS NOT NULL`. Keine Spalte `team_id` in `history`; Teamzuordnung später per Join auf `appointment.team_id`. Test `history_has_indexes_for_objects_and_bundles` fragt `pg_indexes` ab.
- **Architekturtest** `every_write_operation_records_history_or_is_an_exception` (`architecture.rs`): Jede Datei in `crates/domain/src` mit `register_operation!(` und `MODE: Mode = Mode::Write` muss `record_change(` enthalten (Kommentare vorher entfernt) oder in `WRITE_WITHOUT_HISTORY` mit Begründung stehen. Ausnahmen: `notifications/delivery.rs` (Zustellzustand, K-003) und `teams/purge.rs` (keine Änderung, kein Ereignis, #193). `history_exceptions_are_still_needed` meldet veraltete Einträge. Textsuche pro Datei: Sie sieht nicht, ob jeder Pfad `record_change` erreicht; `record_change (` mit Leerzeichen umgeht sie. Gegenprobe: das verborgene `record_change` in `teams/rename.rs` ließ den Test mit Dateinamen scheitern.
- **Stolperstein:** `cargo run -- migrate` und `cargo sqlx prepare` bauen `chronos-core`, dessen Makro `_sqlx_migrations` abfragt; auf einer frischen Datenbank scheitert der Build. Erst `SQLX_OFFLINE=true cargo run --locked -- migrate`, dann `prepare`. Schlägt `prepare` fehl, löscht es die Dateien in `.sqlx` (`git checkout -- .sqlx`).

## Schemadatei (#117)
`chronos schema` gibt `Frame::schema_document()` aus: `{"operations": Frame::describe()}`. `describe()` bleibt eine reine Liste (Snapshot-Test), das Dokument ist die Hülle für die Datei. Konsument ist `frontend/packages/api` (siehe `code/frontend.md`). Der Test `schema_document_lists_operations_sorted_by_name` läuft im Testbinary des Rahmens (dort sind die Beispieloperationen registriert), `tests/cli.rs` prüft `{"operations": []}` am echten Binary.

## Namen
Code-Namen und Fehlermeldungen sind englisch (`docs/README.md` Regel 4, Glossar); deutsch bleiben Kommentare, Doc-Kommentare außerhalb von Schema-Typen und die Hilfetexte von `clap` (nicht übersetzt). Das Ticket #101 wurde am 2026-11-27 auf englische Namen umgestellt (`actor`, `occurred_at`, `action`, `object`, `previous_state`, `correlation_id`, `bundle_id`; `previous_state` ist seit #173 keine Verlaufsspalte mehr). Abweichung: `object` ist als `object_kind` und `object_id` umgesetzt. Rust-Felder von `Change`: `previous_state`, `new_state`; beide nur für die Vorschau des Probelaufs, der Verlauf speichert keines von beiden (`Frame` schreibt `history` ohne sie). Beispiel-Tabelle im Test: `example_note`.

## Tests
- `crates/chronos/tests/operationsrahmen/` (`main.rs`, `beispiel.rs`; Dateiname deutsch, Inhalt englisch): Beispieloperationen im Test, `#[sqlx::test]`; Snapshot mit `insta` in `snapshots/`. Gezielt: `cargo nextest run -E 'test(operationsrahmen)'`.
- `architecture.rs`: `domain_does_not_reach_adapters` (Kanten) und `domain_gets_no_database_connection_without_the_frame` (sucht in `crates/domain/src` Bausteine wie `PgPool`, `.begin(`, `chronos_core::db`, `Context::new`; reine Textsuche, ein Kommentar mit diesen Wörtern schlägt auch an).
- `history_stores_no_previous_state` (im Rahmen-Testbinary) fragt `information_schema.columns` ab und belegt, dass `history.previous_state` fehlt (#173).
- Gegenprobe in #101: absichtlich `PgPool` in `domain` und eine Kante zu `chronos-adapters` eingebaut, beide Tests schlugen fehl.
- Schemaänderung bewusst übernehmen: `cargo insta review` (oder `INSTA_UPDATE=always`). CI: `cargo insta test --check --workspace`.

## Stolpersteine
- **`sqlx` 0.9 verlangt `&'static str`** für `query`/`query_scalar` (Fehler „dynamic SQL strings should be audited“). Dynamische Tabellennamen in Tests über ein `match` auf Literale lösen.
- **`cargo insta test` kennt kein `--locked`;** Argumente nach `--` gehen an den Testrunner, nicht an Cargo.
- Jede neue Abhängigkeit eines Crates ändert `Cargo.lock`; erst einmal ohne `--locked` bauen, dann einchecken.
- Die Feature-Liste von `sqlx` braucht `uuid` und `json` für `Uuid` und `serde_json::Value` in Bindings.
- Doc-Kommentare auf Typen, die das Schema ableiten, landen im Schema (und damit beim Assistenten): Englisch schreiben.
- **Messwerte (Spike-Erweiterung E-005a):** Rahmen in `crates/core` ohne `db.rs` und Unit-Tests 467 Codezeilen (649 physische Zeilen, ohne Leer- und Kommentarzeilen gezählt, `tokei` fehlte); Operation `notes.create` 21 Codezeilen, alle fünf Beispieloperationen 149. ADR-005 schätzte 200 bis 400 Zeilen für den Rahmen.

## Verhalten im Detail
- **Probelauf** schreibt `history` und `outbox` mit und rollt erst dann zurück, damit er dieselben Fehler zeigt wie `Apply` (etwa einen Akteur ohne `person`-Zeile, SQLSTATE `23503`).
- **Doppelte Operationsnamen** lässt `Frame::new` per Panic am Start auffallen (`Registration::find` nähme sonst den ersten Treffer).
- **Architekturtest:** Kommentare werden vor der Textsuche entfernt; `Pool` deckt `PgPool`, `PoolConnection` und `Pool<Postgres>` ab. Bleibt Textsuche und kein Beweis; den Rest sichert der nicht öffentliche `Context`-Konstruktor.
- **CI:** `cargo insta test --check --workspace --test-runner nextest --unreferenced=reject` ersetzt `cargo nextest run`, meldet offene und verwaiste Snapshots, die Suite läuft einmal. Lokal geprüft, Gegenprobe mit veraltetem Snapshot schlug fehl.

- **`bundle_id` bei `team.restore` (#411):** je zurückgeholtem Team ein Eintrag mit Aktion `team.restore` und der Gruppenkennung der ursprünglichen Löschung als `bundle_id` (dieselbe wie bei `team.delete`).

## Offen
Wie Gäste ihre `person`-Zeile bekommen: seit #447 legt `GuestStore::join` sie an (siehe [Gäste](gaeste.md)); der Rahmen legt sie nicht an. Offen bleiben HTTP und Cookie (#448) und der Gast-Zugriff in Operationen (#449). Freigabe-Beleg und Stapel (F-015), Verlaufsanzeige und Wiederherstellung (F-017), Bündel-ID-Vergabe für Stapel des Assistenten (F-015) und Zeitraumsregeln (F-016), Schemaquelle `schemars`/`utoipa` (E-005a).
