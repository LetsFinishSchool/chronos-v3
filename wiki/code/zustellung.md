---
title: Zustellung (Tabelle notification)
type: code
sources:
  - issue:#315
  - issue:#321
  - issue:#504
  - issue:#323
  - issue:#251
  - issue:#500
  - issue:#424
  - crates/domain/src/notifications/messages.rs
  - crates/chronos/tests/notification_messages.rs
  - crates/domain/src/notifications/appointments.rs
  - crates/chronos/tests/notification_appointments.rs
  - crates/chronos/tests/worker/appointments.rs
  - i18n/de/notifications.ftl
  - issue:#333
  - crates/chronos/migrations/20261223100000_notification_log_views.sql
  - crates/chronos/tests/notification_log.rs
  - crates/worker/src/delivery.rs
  - crates/worker/src/delivery/render.rs
  - crates/domain/src/notifications/delivery.rs
  - crates/chronos/src/delivery_config.rs
  - crates/chronos/tests/worker/delivery.rs
  - crates/chronos/tests/notification_delivery.rs
  - issue:#325
  - issue:#388
  - issue:#394
  - issue:#395
  - issue:#520
  - crates/channels/src/email.rs
  - crates/channels/src/email/tests.rs
  - crates/chronos/src/smtp_config.rs
  - issue:#326
  - issue:#478
  - issue:#507
  - crates/domain/src/responses/remind.rs
  - crates/domain/src/notifications/reminders.rs
  - crates/worker/src/reminders.rs
  - crates/channels/src/testing.rs
  - crates/channels/src/push.rs
  - crates/chronos/src/push_config.rs
  - docs/arc42/09-entscheidungen/ADR-004-sprache-und-laufzeit.md
  - docs/arc42/09-entscheidungen/ADR-008-sitzung-und-gast-identitaet.md
  - crates/channels/src/lib.rs
  - crates/core/src/costs.rs
  - crates/domain/src/notifications/planner.rs
  - crates/domain/src/notifications/plan.rs
  - crates/worker/src/plan_consumer.rs
  - crates/chronos/tests/notification_plan.rs
  - crates/chronos/tests/worker/plan.rs
  - crates/chronos/migrations/20261218020000_notification.sql
  - crates/domain/src/notifications.rs
  - crates/chronos/tests/notification.rs
  - docs/arc42/08-konzepte/K-003-ereignisse-und-benachrichtigung.md
  - docs/req42/06-qualitaet/QA-004-zuverlaessige-benachrichtigung.md
confidence: high
last-verified: 2026-12-25
---

# Zustellung (Tabelle `notification`)

Protokoll und Warteschlange in einem: eine Zeile je Ereignis (`outbox.id`), Empfänger und Kanal. Nur Zeilenzugriff und Statusübergänge in `chronos_domain::notifications`; Der Zustelllauf steht seit #323 (siehe unten), der E-Mail-Kanal steht seit #325, Push folgt (#326).

## Idempotenz
- `UNIQUE (event_id, recipient, channel)`; `insert_planned` nutzt `ON CONFLICT DO NOTHING` und gibt `false` zurück. Die bestehende Zeile bleibt unverändert (auch `params`).
- Der Ersatzkanal E-Mail ist eine eigene Zeile mit `fallback_of`, hat also einen anderen Kanal und kollidiert nicht.

## Status
```
pending --claim_due--> sending --mark_sent--> sent
   ^                      |--- mark_failed --> failed
   '------ mark_retry ----|
pending, sending --mark_skipped--> skipped
```
- Übergänge nur über `claim_due`, `mark_sent`, `mark_retry`, `mark_failed`, `mark_skipped`. Jede Funktion ist ein `UPDATE … WHERE status = <erlaubt>`; trifft es keine Zeile, kommt `InvalidTransition` (mit aktuellem Status) oder `NotFound`.
- `claim_due(connection, limit)` ist ein einzelnes `UPDATE … WHERE id IN (SELECT … FOR UPDATE SKIP LOCKED)`: setzt `sending`, zählt `attempts` hoch. Fällig ist `next_attempt_at IS NULL OR <= now()`. Es muss im Autocommit laufen, sonst sehen andere die Übernahme erst nach dem Commit.
- `mark_skipped(reason)` speichert den Grund in `last_error` (es gibt keine eigene Spalte).
- `last_error` wird auf 500 Zeichen gekürzt. **Bereinigen muss der Aufrufer** (keine Tokens, Adressen, Abo-Endpunkte); das Modul kann das nicht erkennen.
- CHECK `sent_at` gesetzt genau dann, wenn `status = 'sent'`.

## Stolpersteine
- Eine in `sending` hängende Zeile (Absturz nach `claim_due`) beendet seit #323 `notification.recover` als `failed`/`unknown_outcome` (nie blind wiederholt).
- Neue `query!`-Makros brauchen eine migrierte Datenbank, aber `chronos migrate` baut ohne Cache nicht. Dann `cargo sqlx migrate run --source crates/chronos/migrations` und danach `cargo sqlx prepare --workspace -- --all-targets`.
- Der Nebenläufigkeitstest hält die Sperre des ersten Aufrufers in einer offenen Transaktion (Test mit zwei Verbindungen).

## Planung und Kanalschnittstelle (#321)
- **`chronos-channels`:** Trait `Channel` (`name()`, `send(&Message, &Target) -> Result<Outcome, ChannelError>`), `Message` (fertiger Betreff, Text, URL), `Target` (`Push(PushTarget)` oder `Address`), `Outcome` (`Delivered`, `TargetGone`), `ChannelError { retryable, reason }`. Die Rückgabe ist `impl Future + Send` statt `async fn`, weil die Lint `async_fn_in_trait` bei öffentlichen Traits anschlägt. `Debug` von `Target` und `PushTarget` zeigt nichts vom Inhalt. `Outcome` und `TargetGone` sind eine eigene Festlegung (die Aufgabe nannte den Typ nicht).
- **`CostSink` statt `CostRecorder`:** Die Aufgabe nannte den Trait `CostRecorder`, den Namen belegt aber seit #314 die konkrete Struktur in `core::costs`. Der PO entschied (Session #321): Trait `CostSink` und `NoopCostSink` (loggt nur). #504 setzt die echte Implementierung `RecordingCostSink` auf die Struktur auf. **Seit #325 ist `CostSink` die Hülle** (siehe E-Mail-Kanal): `Cost` und `record` entfielen.
- **`Planner`** (`domain::notifications`): zustandslos, `const EVENT` und `fn plan(db, &OutboxEvent) -> Vec<Planned { recipient, params }>`, **ohne `&self`**, weil die Registrierung wie bei Operationen über `inventory` läuft (`register_planner!`, kein zweites Verzeichnis). `planned_events()` liefert die Namen für den Worker.
- **`notification.plan`** (`Scope::Rule`, Schreiben, Parameter `event_id`): liest das Ereignis aus `outbox`, ruft den Planer, entscheidet je Empfänger die Kanäle über `targets_of` (Push bei mindestens einem Abo, E-Mail bei bestätigter Adresse; Einstellungen siehe unten, #395). Ohne nutzbaren Kanal entsteht über `insert_skipped` eine Zeile `skipped` mit `last_error = "no_target"` auf Kanal `push` (die Tabelle verlangt einen Kanal). Ergebnis `{planned, skipped, existing}`; Verlauf: ein Eintrag je Empfänger mit neuen Zeilen (`object_kind = person`). Kein Planer oder unbekanntes Ereignis: `validation_error` bzw. `not_found`, nichts wird geschrieben.
- **`PlanConsumer`** (`crates/worker`): ruft `Frame::execute(rule_principal, "notification.plan", {event_id}, correlation_id)`. `chronos worker` registriert ihn für `planned_events()`; Ereignisse ohne Planer bleiben „ohne Verbraucher“. Ein Fehler lässt das Ereignis unverarbeitet (Wiederholung beim nächsten Lauf).
- **Grenzfall:** Bekommt eine Person nach einer `skipped`-Zeile später ein Abo, legt ein erneutes Planen für dasselbe Ereignis keine Push-Zeile an (derselbe Schlüssel `(event, Empfänger, push)`). Umgekehrt entsteht beim erneuten Planen eine zusätzliche `skipped`-Zeile auf `push`, wenn ein Empfänger, der vorher nur E-Mail hatte, keinen nutzbaren Kanal mehr hat.
- **Tests:** `tests/notification_plan.rs` (Test-Planer, Idempotenz, Kanalwahl, `skipped`, HTTP 404, Verlauf), `tests/worker/plan.rs` (Consumer, Fehlerfall). Planer in Testbinaries melden sich mit `register_planner!` an und gelten nur dort.
- **Stolperstein:** Läuft die Suite mit hoher Parallelität gegen eine Datenbank, scheitern Tests mit Zeitüberschreitung; `cargo nextest run -j 2` lief grün.
- **Stolperstein Sperre (#321):** Der Worker sperrte Ereignisse mit `FOR UPDATE`; `notification.plan` läuft auf einer anderen Verbindung und braucht für den Fremdschlüssel `notification.event_id` eine `KEY SHARE`-Sperre auf dieselbe Zeile, der Aufruf hing endlos. Seither `FOR NO KEY UPDATE SKIP LOCKED` in `core/src/outbox.rs`; zwei Worker schließen sich weiter aus.

## Zustelllauf (#323)
- **Semantik:** höchstens einmal je Kanal. Vorschlag zu K-003 in `wiki/proposals/2026-12-23-zustellsemantik-wiederholung-k003.md` (status offen).
- **Aufteilung:** Der Worker darf kein `sqlx` (Kapitel 5), also laufen drei Operationen als Regel (`Scope::Rule`, nicht über HTTP erreichbar) in `domain/notifications/delivery.rs`: `notification.recover` (hängende Zeilen), `notification.claim` (übernimmt fällige Zeilen der **konfigurierten** Kanäle und liefert Art, Parameter, Sprache, Zeitzone und aktuelle Ziele) und `notification.settle` (`sent`, `retry`, `failed`, `skipped`; legt beim Rückfall die E-Mail-Zeile an). Das Ergebnis von `claim` enthält Abo-Schlüssel und Adressen und darf nicht geloggt werden. Erloschene Abos entfernt der Worker mit `push_subscription.remove_expired`.
- **Worker (`crates/worker/src/delivery.rs`):** `run_delivery` (Schleife, gleiches Stoppsignal wie `run_purge`, `tokio::join!` in `chronos worker`), `deliver_due` (ein Takt), `ChannelRegistry` (Kanäle nach Name; `Channel` ist nicht objektsicher, deshalb intern ein Wrapper), `Renderer`. Taktung über `CHRONOS_WORKER_POLL_MS`. In `chronos worker` ist die Registry noch leer: Zeilen bleiben `pending`, beim Start warnt der Lauf je fehlendem Kanal. #325/#326 melden ihre Kanäle dort an.
- **Je Takt:** `recover`, dann `claim` (Standard **eine** Zeile je Übernahme: ein abgebrochener Lauf ließe sonst alle übernommenen, unversandten Zeilen als `unknown_outcome` enden), rendern, senden, `settle`. Schlägt `settle` fehl, bleibt die Zeile `sending` und endet nach der Frist als `unknown_outcome`.
- **Urteil je Zeile:** kein Ziel mehr → `skipped`/`no_target`; Text fehlt → `failed`/`no_template` (Format-/Parameterfehler: `render_error`); mindestens ein Ziel zugestellt → `sent`; sonst vorübergehender Fehler → `retry` (bei letztem Versuch `failed`/`max_attempts: <Grund>`); sonst dauerhafter Fehler → `failed`; nur `TargetGone` → `failed`/`target_gone`. Push geht an alle Abos der Person.
- **Rückfall:** `failed` oder `skipped` auf `push` → `insert_email_fallback` (Zeile `email` mit `fallback_of`, nur bei bestätigter Adresse, `ON CONFLICT DO NOTHING`). E-Mail hat keinen Rückfall.
- **Text:** `Renderer` mit `chronos_i18n::Catalog`; Schlüssel `notification-<art>-title` und `-body`, Art mit `-` statt `.` und `_` (`appointment.created` → `notification-appointment-created-title`). Parameter aus `notification.params`; Zeichenketten in Parametern, deren Name auf `_at` endet, werden als UTC-Zeitpunkt (RFC 3339) in der Zeitzone des Empfängers formatiert (de `01.07.2026, 18:30`, en `2026-07-01 18:30`); `params.url` wird zur Nachrichten-URL, sonst `/`. Die Texte selbst liefert #251, bis dahin nur Testkataloge.
- **Neue Spalten (Migration `20261223000000`):** `notification.claimed_at` (setzt `claim_due`, Grundlage der Frist) und `person.time_zone` (nullable, **noch ohne Operation zum Setzen**; Rückfall `Europe/Berlin` nach K-007).
- **Konstanten und Umgebung:** `CHRONOS_DELIVERY_MAX_ATTEMPTS` (5), `CHRONOS_DELIVERY_RETRY_DELAYS_SECS` (`60,300,1800,7200`; nach dem letzten Wert gilt dieser weiter), `CHRONOS_DELIVERY_STUCK_SECS` (600), dazu `CHRONOS_WORKER_POLL_MS` (2000). Ungültige Werte (null, keine Zahl) verweigern den Start, ohne den Wert zu nennen.
- **Tests:** `tests/notification_delivery.rs` (Operationen), `tests/worker/delivery.rs` (Wiederholung mit echten Wartezeiten, Höchstzahl, Rückfall, kein zweiter Rückfall, erloschenes Abo, Sprachen, `no_template`, fehlender Kanal, Neustart mit abgebrochener Task, Protokoll-Stichprobe per SQL: `notification` → `outbox` (Ereignis, Akteur, `created_at`) und `history` über `correlation_id`). Testkanäle (`Probe`) statt echter Kanäle.
- **Zeitgrenze des Versands:** Der Lauf bricht den Versand einer Zeile (alle Ziele zusammen) nach der Hälfte von `CHRONOS_DELIVERY_STUCK_SECS` mit `failed`/`send_timeout` ab (Ausgang unklar, nicht wiederholt, Rückfall). Sonst könnte `recover` eine noch laufende Zeile beenden und der Push trotzdem ankommen. Kanäle von #325/#326 sollten ihr eigenes, kürzeres Timeout haben.
- **Grenzen:** `next_attempt_at` berechnet die Anwendung (`Timestamp::now()`), `claimed_at` die Datenbank; bei Uhrabweichung verschiebt sich die Wartezeit um den Versatz. Das Zeitformat des Renderers kennt nur de und en (jede andere Sprache bekäme das deutsche Format); eine neue Sprache braucht dort einen Eintrag.
- **Stopp:** Ein Stoppsignal wartet einen laufenden Versand ab, höchstens bis zur Hälfte von `CHRONOS_DELIVERY_STUCK_SECS`; wird der Prozess vorher beendet, endet die Zeile als `unknown_outcome`. `params.url` wird nicht geprüft (Planer sind vertrauenswürdig); mit #251 auf relative Pfade einschränken.

## E-Mail-Kanal (#325)
- **`EmailChannel<S: CostSink>`** (`channels/src/email.rs`) mit `lettre` (Features `builder`, `smtp-transport`, `tokio1`, `tokio1-rustls`, `ring`, `webpki-roots`; kein `native-tls`, `cargo deny` grün). Klartext, UTF-8, Kopfzeile `Auto-Submitted: auto-generated`, Zeitgrenze 30 s. `SmtpConfig`/`SmtpTls` (`starttls` Port 587, `implicit` Port 465); `Debug` verbirgt das Passwort.
- **Änderung an `Channel::send`:** Es bekommt `&Charge { person, team, trigger_name, correlation_id }`; `Charge::meta(provider, unit)` macht daraus das `CallMeta` der Hülle (Team, sonst Person). Ohne diese Angaben kann ein Kanal die Kosten nicht zuordnen (K-005); der Zustelllauf (#323) baut sie aus `notification.claim` (`recipient` neu in `Delivery`, Art und Korrelations-ID waren da); `team` ist dort bisher `None`, weil die Zeile das Team nicht kennt. Die Aufgabe nannte `CostRecorder`, gemeint ist wie in #321 `CostSink`.
- **Fehlerabbildung:** 4xx → `retryable`; 5xx und ungültige Empfängeradresse → nicht wiederholbar; keine Verbindung, TLS oder Zeitüberschreitung → `retryable`. Gründe sind feste Texte ohne Adresse und Passwort.
- **Kosten:** Anbieter `smtp`, Menge 1, nur wenn der Server erreicht wurde (angenommen oder mit SMTP-Code abgelehnt, auch 4xx/5xx). Verbindungs- und Zeitfehler sowie eine Adresse, die gar nicht zum Server geht, kosten nichts. **Hülle (PO-Entscheidung 2026-12-23):** Die Architekturregel zu K-005 Regel 4 (#316) verlangt `.metered(` in jeder Kanaldatei mit Anbieter-Client. Darum hat `CostSink` nur noch `metered(meta, call) -> Settled`, dieselbe Form wie `CostRecorder::metered`: Der Kanal übergibt den Versand als `Metered::Succeeded|Failed { billing }` (Menge 1, Betrag `MicroEur::ZERO`, den Preis setzt `RecordingCostSink` aus dem Tarif, #504), das Ergebnis kommt unverändert zurück. `NoopCostSink` (nur Tests) führt den Aufruf aus und loggt, bucht nichts; der Worker nutzt seit #504 `RecordingCostSink`. Der Push-Kanal (#326) nutzt dieselbe Methode mit `charge.meta("web-push", "push")`. Ein Fehler beim Buchen (`Settled::booking`) macht eine zugestellte Mail nicht zum Fehler (sonst Doppelversand), er wird geloggt.
- **Konfiguration** (`chronos/src/smtp_config.rs`): `CHRONOS_SMTP_HOST|PORT|USER|PASSWORD|FROM|TLS`. Ohne (oder mit leerem) Host: kein Kanal, Warnung im Log, Worker läuft. `FROM` ist mit Host Pflicht; `USER` und `PASSWORD` nur gemeinsam. Fehlermeldungen nennen die Variable, nie den Wert. `chronos worker` baut den Kanal bisher nur und verwirft ihn; #323 registriert ihn.
- **Lizenz:** `quoted_printable` (von `lettre` mit `builder`) ist 0BSD, daher in `deny.toml` unter `licenses.allow`.
- **Tests:** In-Modul-Tests mit einem Tokio-Listener als Mock-SMTP-Server (kein weiterer Dev-Abhängigkeits-Zugang): Erfolg, 4xx nach `RCPT` und nach `DATA`, 5xx, nicht erreichbar, ungültige Adresse. Der Test baut den Transport mit `builder_dangerous` (ohne TLS) über den privaten Konstruktor `with_transport`.

## Termin-Ereignisse (#251)
- **Planer** `AppointmentCreatedPlanner`, `…UpdatedPlanner`, `…CancelledPlanner` in `domain/notifications/appointments.rs`, über `register_planner!` angemeldet; `chronos worker` registriert den `PlanConsumer` automatisch über `planned_events()`. Sie lesen den Termin zum Planungszeitpunkt (eigene Abfrage ohne Löschfilter); fehlt er oder ist gelöscht, wird nichts geplant und `info` geloggt.
- **Empfänger:** `teams::person_members_of` (Mitglieder des Teams mit eigener Zeile, nicht die der Unter-Teams seit #481, nur Art `person`, dritte SQL-Umsetzung der Regel neben `is_member` und `teams_of`), ohne `outbox.actor`. **Entscheidung der Story (Annahme):** Wer ändert, bekommt keine Meldung über die eigene Änderung. **Filter nach Rückmeldung (#500, M-004):** `filter_by_response` lässt nur bei `appointment.updated` Personen weg, die für **diesen** Termin die Antwort `declined` haben; offen (keine Zeile) und `accepted` bleiben, „angelegt“ und „abgesagt“ bleiben ungefiltert. Die Antwort wird wie die Mitglieder **beim Planen** gelesen (`responses::list_responses_of_appointment`), nicht beim Auslösen: Wer zwischen Ereignis und Planen absagt, bekommt nichts.
- **`appointment.updated`:** nur wenn `changed` eines von `title`, `starts_at`, `ends_at`, `location`, `kind` enthält (Konstante `VISIBLE_CHANGES`); reine Beschreibungsänderung plant nichts. `previous_starts_at|ends_at` aus dem Ereignis gehen in die Parameter.
- **Parameter:** `appointment_id`, `title`, `starts_at`, `ends_at`, `location`, `time_zone`, `kind`, `changed`, `time_changed`, `actor` und `actor_known` (der Text sagt „Jemand“/„Someone“, wenn kein Anzeigename da ist), `team`, `url` (`/termine/<id>`). Keine Beschreibung. Ein Ereignis `appointment.reinstated` (F-003/M-004) hat noch keinen Planer.
- **Renderer:** Nennt `params.time_zone` eine Zone, werden alle `*_at`-Werte in dieser Zone mit Zonenkürzel (`%Z`, zum Beispiel `12:30 EDT`) formatiert, sonst wie bisher in der Zone des Empfängers. Bool-Parameter werden Text (`true`/`false`) für Selektoren in Fluent; `url` gilt nur als Pfad der eigenen Seite (`/…`, nicht `//…`), sonst `/`. **K-007-Hinweis:** Der Server kennt die Zone der Person nicht (nur der Browser), deshalb zeigt die Nachricht die Zone des Termins.
- **Texte:** `i18n/{de,en}/notifications.ftl`, Schlüssel `notification-appointment-created|updated|cancelled-title|body`.
- **Tests:** `tests/notification_appointments.rs` (Empfänger, Auslöser, Unter-Team, Beschreibung, gelöscht, Wiederholung, Gäste, gelöschtes Unter-Team, Filter nach Antwort), `tests/worker/appointments.rs` (Sprache, Zone, Verschiebung, Ende-zu-Ende bis `sent`).
- **Stolperstein:** jiff 1.x: `Timestamp::to_zoned_datetime(zone)` statt `to_zoned`. Bei hoher Maschinenlast brauchen volle Testläufe sehr lange; gezielte Läufe mit `-E 'binary(…)'`.

## Terminnachrichten (#424)
- **Planer** `MessagePostedPlanner` (`domain/notifications/messages.rs`, Ereignis `message.posted`), Muster wie #251: Empfänger `person_members_of` (nur Mitglieder des Teams selbst, keine Vererbung seit #481), ohne `outbox.actor` (Autor). Eine Benachrichtigung je Nachricht, keine Bündelung (PO 2026-12-23; Bündelung nach QA-010 wäre eine eigene Story). `actor_display_name` aus `appointments.rs` wird wiederverwendet (`pub(super)`). Die Registrierung im Worker läuft von selbst über `planned_events()`, `main.rs` blieb unverändert.
- **Parameter:** `appointment_id`, `title`, `author` und `author_known` (Text sagt „Jemand“/„Someone“ ohne Anzeigenamen), `team`, `url` (`/termine/<id>`). **Kein Nachrichtentext** in Parametern, Betreff oder Text (Push auf dem Sperrbildschirm); Tests suchen den Text in `params` und im gerenderten Text.
- **Gelöscht:** Termin, Team oder Nachricht (`deleted_at`) inzwischen gelöscht oder eine Systemnachricht (`kind`): nichts geplant, `info` im Log. Termin und Team werden über `message.appointment_id` gelesen, nicht aus der Nutzlast des Ereignisses.
- **Texte:** `notification-message-posted-title|body` in `i18n/{de,en}/notifications.ftl`.
- **Tests:** `tests/notification_messages.rs` (Empfänger, Unter-Team ohne Vererbung, Autor ausgeschlossen, Wiederholung, eine Zeile je Nachricht, kein Text, gelöschte Nachricht und gelöschter Termin), `tests/worker/appointments.rs` (Ende-zu-Ende bis `sent`, Sprache de/en).
- **Stolperstein:** Ein Testbinary braucht `use chronos_domain as _;`, sonst fehlt die Operation (`UnknownOperation`). Ist Port 54329 belegt, eigene Datenbank starten (siehe `nachrichten.md`).

## Auswertung per SQL (#333)
Nur für den Betreiber, ohne Operation und Oberfläche (Entscheidung PO 2026-12-18). Migration `20261223100000_notification_log_views.sql` legt zwei Sichten an; `chronos_app` darf nur lesen (die Default-Privilegien vergeben auch Schreibrechte auf Sichten, die Migration entzieht sie).

- **`notification_log`** (je Zeile von `notification`): `notification_id`, `event_name` (`outbox.event`), `event_created_at`, `trigger_actor_id`, `trigger_actor_kind` (`person`, `guest`, `rule`), `recipient`, `channel`, `status`, `attempts`, `last_error`, `created_at`, `sent_at`, `correlation_id`, `fallback_of`. Bewusst ohne `params`, Adressen und Abo-Schlüssel; `last_error` ist vom Aufrufer bereinigt. Ein Test sichert die Spaltenliste ab. Für das Wochenbudget (#27) trägt der Index `(recipient, created_at)` aus #315.
- **`notification_delivery_rate`** (je Kanal und Kalendertag nach **UTC**, unabhängig von der Sitzungszeitzone): `sent`, `failed`, `skipped`, `delivery_rate = sent / (sent + failed)`. Ohne Versuch (nur `skipped`, `pending`, `sending`) ist die Quote `NULL`; offene Zeilen zählen nicht.
- **Rückführung:** `correlation_id` der Zeile ist die des auslösenden Aufrufs; sie führt zu `outbox` (Ereignis, Akteur, Zeitpunkt) und `history` (Aktion, Akteur, `occurred_at`). Der Auslöser steht auch direkt in der Sicht. `trigger_actor` und `event_id` sind NOT NULL mit Fremdschlüssel, eine Zeile ohne Auslöser ist nicht speicherbar.
- **Tests:** `tests/notification_log.rs` (gemischte Ergebnisse, Tagesgrenze UTC, Spalten und Rechte, 100-%-Prüfung, NULL/Fremdschlüssel, Stichprobe `sent` → `outbox` und `history` über den echten Weg `appointment.create` → `notification.plan` → Zustellung).

### Beispielabfragen
```sql
-- Zustellungen je Auslöser (wer löst wie viele Benachrichtigungen aus, mit Ergebnis)
SELECT trigger_actor_id, status, count(*)
FROM notification_log
GROUP BY trigger_actor_id, status
ORDER BY trigger_actor_id, status;

-- Endgültig fehlgeschlagene der letzten 24 Stunden
SELECT notification_id, event_name, recipient, channel, attempts, last_error, created_at, correlation_id
FROM notification_log
WHERE status = 'failed' AND created_at >= now() - interval '24 hours'
ORDER BY created_at DESC;

-- Quote je Kanal und Woche (Wochen nach UTC, Montag als Beginn)
SELECT channel,
       date_trunc('week', day::timestamp)::date AS week,
       sum(sent) AS sent, sum(failed) AS failed, sum(skipped) AS skipped,
       round(sum(sent)::numeric / NULLIF(sum(sent) + sum(failed), 0), 4) AS delivery_rate
FROM notification_delivery_rate
GROUP BY channel, week
ORDER BY week DESC, channel;

-- Eine Zustellung zum Ereignis und zur Aktion zurückverfolgen
SELECT l.notification_id, l.event_name, o.created_at AS event_at,
       h.action, h.actor, h.occurred_at
FROM notification_log l
JOIN outbox o ON o.correlation_id = l.correlation_id
LEFT JOIN history h ON h.correlation_id = l.correlation_id
WHERE l.notification_id = 42;
```
**Stolperstein:** Die Rückführung über `correlation_id` kann mehrere Ereignis- und Verlaufszeilen liefern, wenn ein Aufruf mehrere erzeugt; dann zusätzlich mit `o.id` (über `notification.event_id`) einschränken. Die Sichten zeigen Zeilen aller Personen: Zugriff nur für den Betreiber auf der Datenbank, nicht für die Anwendung nach außen.

## Web-Push-Kanal (#326)
- **`PushChannel`** (`channels/src/push.rs`, Kanalname `push`): ein gemeinsamer `reqwest`-Client (rustls mit `ring`, Zeitlimit 15 s, keine Weiterleitungen), `web-push-native` für Verschlüsselung (RFC 8291) und VAPID. Nutzlast `{"title","body","url"}` aus `Message`, `TTL: 86400`, `Urgency: normal`, VAPID-Token läuft nach 12 Stunden ab. TTL und VAPID-Dauer teilen sich in der Bibliothek einen Wert; der Kanal überschreibt deshalb den Header `TTL` nach dem Bauen.
- **Abbildung der Antwort:** 2xx → `Delivered`; 404/410 → `Outcome::TargetGone` (die Aufgabe nannte es `SubscriptionGone`, der bestehende Name gilt für alle Kanäle); 429/503 → wiederholbar, mit `retry_after`, wenn `Retry-After` ganze Sekunden nennt (die Datumsform wird ignoriert); übrige 5xx wiederholbar; alle anderen Status und fehlerhafte Abo-Daten dauerhaft. Netzfehler sind wiederholbar, der Grund nennt nie den Endpunkt (`reqwest`-Fehlertexte enthalten ihn).
- **Kosten (K-005, Regel 4):** `PushChannel<S: CostSink>` meldet jeden Aufruf über `CostSink::metered` (Anbieter `web-push`, Einheit `push`, Menge 1, Betrag 0). Berechenbar ist, was den Push-Dienst erreicht hat, gleich mit welcher Antwort; Netz- und Zeitfehler melden ohne Posten. Ein Fehler beim Buchen lässt die Zustellung nicht scheitern. `chronos worker` nutzt seit #504 `RecordingCostSink` (siehe [Kostenerfassung](kostenerfassung.md)).
- **`ChannelError.retry_after`** (`Option<Duration>`, neu) und `ChannelError::retryable_after`: der Zustelllauf (#323) wertet es noch nicht aus und nutzt seine eigenen Wartezeiten. Das Abo löscht der Zustelllauf bei `TargetGone` über `push_subscription.remove_expired` (#328, siehe [Zustellziele](zustellziele.md)); dieser Task liefert nur das Ergebnis. Der Lauf reagiert darauf über `gone` (siehe Zustelllauf).
- **Endpunkt:** Der Kanal ruft nur `https://`-Endpunkte auf (zweite Sperre neben `push_subscription.add`). Ziele in internen Netzen (Loopback, Cluster, Metadaten-IP) werden nicht geprüft, eine bewusste Restlücke. `Retry-After` wird auf 24 Stunden gekappt.
- **VAPID-Schlüssel:** `VapidKey::from_base64url` verlangt genau 32 Byte (`ES256KeyPair::from_bytes` gerät sonst in Panik, Befund E-002b); jeder Fehler ist ein `PushConfigError`, der den Schlüssel nie nennt. Das Subject muss mit `mailto:` oder `https://` beginnen.
- **Konfiguration (`chronos worker`):** `CHRONOS_VAPID_PRIVATE_KEY` (base64url, Secret) und `CHRONOS_VAPID_SUBJECT`; ohne Schlüssel kein Kanal und eine Warnung, ein Schlüssel ohne Subject oder ein ungültiger Wert verhindert den Start (`push_config.rs`). `chronos worker` meldet den Kanal in der `ChannelRegistry` des Zustelllaufs (#323) an. Der öffentliche Schlüssel für `serve` bleibt getrennt (`CHRONOS_VAPID_PUBLIC_KEY`, nicht abgeleitet); dass beide ein Paar sind, prüft niemand.
- **Bibliothek:** `web-push-native` **0.6** statt 0.5 (ADR-004 nennt 0.5): 0.5 zieht über `p256` 0.13 ein `crypto-bigint` 0.5.5 mit RUSTSEC-2026-0387, `cargo deny` scheiterte; 0.6 behebt das. Die Schnittstelle änderte sich nur bei `Auth` (jetzt `[u8; 16]`).
- **Tests:** lokaler Push-Dienst als `axum`-Server (201, 404, 410, 429/503 mit und ohne `Retry-After`, 400, 413, 500, nicht erreichbar); Nutzlast wird mit `web_push_native::decrypt` entschlüsselt; VAPID-Token-Ablauf höchstens 12 Stunden; Schlüssellängen 0–65 Byte ohne Panik.
- **Benachrichtigungseinstellungen** (#394): Ob ein Kanal für eine Ereignisart abgeschaltet ist, steht in `notification_preference`. Siehe [Benachrichtigungseinstellungen](benachrichtigungseinstellungen.md).
- **Eigene CA (#388):** `CHRONOS_SMTP_CA_FILE` (optional, leer = nicht gesetzt) nennt eine PEM-Datei mit einem oder mehreren CA-Zertifikaten, die **zusätzlich** zu den Standard-Wurzeln gelten (für Mailpit mit selbstsigniertem Zertifikat auf Staging). `SmtpConfig.ca_file`; `EmailChannel::new` baut die TLS-Parameter mit `TlsParameters::builder(host).add_root_certificate(..)` und setzt `Tls::Required` (starttls) oder `Tls::Wrapper` (implicit). Zertifikats- und Hostnamenprüfung bleiben an; es gibt keinen Modus ohne TLS. Lese- oder Parsefehler (`CA file <Pfad>: cannot be read (<Art>)` bzw. `contains no valid PEM certificate`) verweigern den Start des Kanals, der Worker bricht ab. Das Lesen passiert synchron beim Aufbau, nicht beim Versand.
- **TLS-Tests (#388):** `email/tests.rs`, Modul `tls`: Mock-Server mit `tokio-rustls`, CA und Serverzertifikat (`localhost`) mit `rcgen` im Test erzeugt (Dev-Abhängigkeiten, `cargo deny` grün). Je Modus: mit CA gelingt der Versand; ohne CA, mit fremder CA und mit falschem Hostnamen (`127.0.0.1` gegen Zertifikat für `localhost`) scheitert er als `retryable`, der Server nimmt keine Mail an. `rcgen` 0.14: `signed_by(&key, &Issuer)`, nicht mehr mit CA-Zertifikat und -Schlüssel.

## Wirkung der Einstellungen (#395)
Entscheidung PO 2026-12-23 (Story #25): Die Einstellung wirkt auch auf geplante, noch nicht versandte Zeilen. Der Grund im Protokoll ist `last_error = 'channel_disabled'` (Konstante `SKIPPED_CHANNEL_DISABLED` in `notifications.rs`).
- **Planen** (`plan.rs`): `channels_with_target` liefert die Kanäle mit Ziel, `disabled_channels(person, event.name)` die abgeschalteten. Abgeschaltet mit Ziel: `insert_skipped` auf genau diesem Kanal mit `channel_disabled` (zählt in `skipped`); erlaubt: `insert_planned`. Ohne jedes Ziel bleibt es bei einer `no_target`-Zeile, auch wenn die Person Kanäle abgeschaltet hat.
- **Versand:** `notification.claim` ruft vor `claim_due` `skip_disabled` auf: ein `UPDATE … FROM notification_preference`, das fällige `pending`-Zeilen der angefragten Kanäle mit abgeschaltetem (Person, `kind`, Kanal) auf `skipped`/`channel_disabled` setzt, ohne `sending` und ohne `attempts`. Das gilt auch für Wiederholungszeilen und Rückfallzeilen. Der Kanal sieht solche Zeilen nie. Zeilen anderer Kanäle als der angefragten bleiben unberührt.
- **Rückfall:** `insert_email_fallback` legt nichts an, wenn E-Mail für die `kind` der Zeile abgeschaltet ist oder deren `last_error` `channel_disabled` ist (Aufruf über `notification.settle` mit diesem Grund).
- **Stolpersteine:** Ein Doc-Kommentar an `PlanSummary` oder die `DESCRIPTION` einer Operation ändert Schema-Snapshot und `frontend/packages/api`; deshalb blieben diese Texte unverändert. Zwischen `skip_disabled` und `claim_due` bleibt ein Zeitfenster von Millisekunden, in dem eine Abschaltung noch zu einem Versand führen kann.
- **Bestätigungsmail** (`ChannelPolicy::UnconfirmedEmail`, #520): Sie ist eine Systemmail und nicht abschaltbar (PO 2026-12-25). Der Planer (`plan_recipient`) liest für sie keine Einstellung, `skip_disabled` überspringt Ereignisse mit `is_system_event` (`n.kind <> ALL($3)`), es entsteht nie `channel_disabled`. Gespeicherte Abweichungen in `notification_preference` werden ignoriert, nicht gelöscht. `scrub_link` wirkt nur noch bei Zeilen ohne Ziel (`no_target`).
- **Tests:** `notification_plan.rs`, `notification_delivery.rs`, `worker/delivery.rs`.

## Kanäle des Workers (#478)
- `delivery_channels(email, push)` in `crates/chronos/src/main.rs` meldet jeden gebauten Kanal an der `ChannelRegistry` an. Früher verwarf ein Platzhalter `drop(email)` den E-Mail-Kanal: Alle E-Mail-Zeilen blieben `pending`, obwohl das Log „email channel is configured“ zeigte. Wer einen neuen Kanal baut, muss ihn dort anmelden; `run_delivery` nennt die angemeldeten Kanäle beim Start (`channels`) und warnt vor Kanälen mit offenen Zeilen.
- Testhilfen: Feature `test-support` von `chronos-channels` (`testing::mock_server`, `EmailChannel::plaintext_for_tests`), genutzt von `crates/chronos/tests/worker/delivery.rs`.

## Erinnerungen an offene Rückmeldungen (#507)
- **Tabelle `response_reminder`** (`UNIQUE (appointment_id, stage, starts_at)`, `skipped` für übergangene Stufen): Merker „schon erinnert“ und Sperre gegen doppelte Läufe. Wird der Termin verschoben, ändert sich `starts_at` und die Stufen laufen neu. `purge_appointments` löscht die Zeilen vor dem Termin (Regressionstest in `tests/team_purge.rs`).
- **Operation `response.remind_due`** (`domain/responses/remind.rs`, `Scope::Rule`, Parameter `now` nur für Tests): nur **Treffen** (Fristen nehmen keine Antwort an), nicht gelöscht, nicht abgesagt, nicht begonnen. `days3` bei höchstens 72 Stunden, sonst `week` bei höchstens 168; die frühere Stufe wird als `skipped` vermerkt. Ein Ereignis `response.reminder` mit `{ appointments: [{ id, stage }] }`, nur bei neuen Zeilen.
- **Takt:** `run_reminders` (`crates/worker/src/reminders.rs`), täglich 08:00 Europe/Berlin (`REMINDER_TIME`, `REMINDER_TIME_ZONE`), Uhr als Parameter (`Clock`). Ein Start nach 08:00 holt den Lauf nach; der Merker „heute gelaufen“ liegt nur im Prozess, doppelte Einträge verhindert die Tabelle.
- **Planer `ResponseReminderPlanner`** (`notifications/reminders.rs`): Mitglieder des Teams (`person_members_of`, keine Vererbung seit #480) ohne `response`-Zeile, eine Nachricht je Person; Params `count`, `more`, `stage` (kürzere), `title_1..3`, `starts_at_1..3`, `url`. Gelöschte, abgesagte und begonnene Termine entfallen beim Planen.
- **Renderer:** `*_at` mit Zähler (`starts_at_2`) wird ebenfalls als Zeitpunkt formatiert. Texte `notification-response-reminder-title|body` mit Fluent-Auswahl über `count` (1, 2, 3, sonst).
- **Tests:** `tests/response_remind.rs`, `tests/notification_reminders.rs`, `tests/worker/reminders.rs`, Renderer-Tests in `render.rs`.
