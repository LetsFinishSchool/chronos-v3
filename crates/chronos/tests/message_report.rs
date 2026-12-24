//! Operation `message.report` (#427) über den Rahmen gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

// Bindet `chronos-domain` ein, damit die Operationen im Verzeichnis der Operationen stehen.
use chronos_core::{ActorKind, Environment, ErrorCode, Frame, Principal, Run};
use chronos_domain as _;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

async fn person(frame: &Frame) -> Principal {
    frame.test_actor(ActorKind::Person).await.unwrap()
}

async fn insert_team(pool: &PgPool, name: &str, parent: Option<Uuid>) -> Uuid {
    sqlx::query_scalar("INSERT INTO team (name, parent_team_id) VALUES ($1, $2) RETURNING id")
        .bind(name)
        .bind(parent)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn join(pool: &PgPool, member: &Principal, team: Uuid) {
    sqlx::query("INSERT INTO membership (person_id, team_id) VALUES ($1, $2)")
        .bind(member.id().uuid())
        .bind(team)
        .execute(pool)
        .await
        .unwrap();
}

/// Ein Treffen, das vor zwei Tagen endete: Melden muss auch danach gehen.
async fn insert_past_appointment(pool: &PgPool, team: Uuid) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO appointment (team_id, kind, title, starts_at, ends_at, time_zone) \
         VALUES ($1, 'meeting', 'Probe', now() - interval '3 days', now() - interval '2 days', \
                 'Europe/Berlin') RETURNING id",
    )
    .bind(team)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn say(pool: &PgPool, appointment: Uuid, author: &Principal, body: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO message (appointment_id, author_id, kind, body) \
         VALUES ($1, $2, 'user', $3) RETURNING id",
    )
    .bind(appointment)
    .bind(author.id().uuid())
    .bind(body)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Team, Termin, Autorin und Melder als Mitglieder, eine Nachricht der Autorin.
struct Scene {
    frame: Frame,
    team: Uuid,
    appointment: Uuid,
    author: Principal,
    reporter: Principal,
    message: Uuid,
}

async fn scene(pool: &PgPool) -> Scene {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let team = insert_team(pool, "Chor", None).await;
    let appointment = insert_past_appointment(pool, team).await;
    let author = person(&frame).await;
    let reporter = person(&frame).await;
    join(pool, &author, team).await;
    join(pool, &reporter, team).await;
    let message = say(pool, appointment, &author, "Ein Text").await;
    Scene {
        frame,
        team,
        appointment,
        author,
        reporter,
        message,
    }
}

async fn report(
    frame: &Frame,
    caller: &Principal,
    message: Uuid,
    reason: &str,
    run: Run,
) -> Result<Value, Value> {
    frame
        .execute(
            caller,
            "message.report",
            json!({ "message_id": message, "reason": reason }),
            Uuid::new_v4(),
            run,
        )
        .await
        .map(|outcome| outcome.result)
        .map_err(|error| serde_json::to_value(error).unwrap())
}

async fn count(pool: &PgPool, table: &str) -> i64 {
    let sql = match table {
        "history" => "SELECT count(*) FROM history",
        "outbox" => "SELECT count(*) FROM outbox",
        "notification" => "SELECT count(*) FROM notification",
        "message_report" => "SELECT count(*) FROM message_report",
        other => panic!("unknown table {other}"),
    };
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

fn assert_refused(error: &Value, field: &str, reason: &str) {
    assert_eq!(error["code"], ErrorCode::ValidationError.as_str());
    assert_eq!(error["params"]["field"], field);
    assert_eq!(error["params"]["reason"], reason);
}

fn assert_not_found(error: &Value) {
    assert_eq!(error["code"], ErrorCode::NotFound.as_str());
    assert_eq!(error["params"], json!({}));
}

#[sqlx::test]
async fn stores_the_report_with_a_copy_of_the_text_after_the_appointment_ended(pool: PgPool) {
    let s = scene(&pool).await;

    let result = report(
        &s.frame,
        &s.reporter,
        s.message,
        "  Beleidigung \n",
        Run::Apply,
    )
    .await
    .unwrap();

    assert_eq!(
        result,
        json!({ "reported": true, "already_reported": false })
    );
    let (reporter, reason, copy): (Uuid, String, String) = sqlx::query_as(
        "SELECT reporter_id, reason, body_copy FROM message_report WHERE message_id = $1",
    )
    .bind(s.message)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(reporter, s.reporter.id().uuid());
    assert_eq!(reason, "Beleidigung");
    assert_eq!(copy, "Ein Text");
}

#[sqlx::test]
async fn the_copy_stays_when_the_message_is_deleted_afterwards(pool: PgPool) {
    let s = scene(&pool).await;
    report(&s.frame, &s.reporter, s.message, "Grund", Run::Apply)
        .await
        .unwrap();

    // Löschen wie `message.delete` es tun wird: Text entfernen, Zeitpunkt setzen.
    sqlx::query("UPDATE message SET body = NULL, deleted_at = now() WHERE id = $1")
        .bind(s.message)
        .execute(&pool)
        .await
        .unwrap();

    let copy: String = sqlx::query_scalar("SELECT body_copy FROM message_report")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(copy, "Ein Text");
}

#[sqlx::test]
async fn reporting_works_after_the_appointment_was_cancelled(pool: PgPool) {
    let s = scene(&pool).await;
    s.frame
        .execute(
            &s.reporter,
            "appointment.cancel",
            json!({ "id": s.appointment }),
            Uuid::new_v4(),
            Run::Apply,
        )
        .await
        .unwrap();

    let result = report(&s.frame, &s.reporter, s.message, "Grund", Run::Apply).await;

    assert_eq!(result.unwrap()["already_reported"], false);
}

#[sqlx::test]
async fn own_system_and_deleted_messages_cannot_be_reported(pool: PgPool) {
    let s = scene(&pool).await;
    let own = say(&pool, s.appointment, &s.reporter, "Mein Text").await;
    let rule = s.frame.test_actor(ActorKind::Rule).await.unwrap();
    let system: Uuid = sqlx::query_scalar(
        "INSERT INTO message (appointment_id, author_id, kind, params) \
         VALUES ($1, $2, 'system', '{}') RETURNING id",
    )
    .bind(s.appointment)
    .bind(rule.id().uuid())
    .fetch_one(&pool)
    .await
    .unwrap();
    let deleted = say(&pool, s.appointment, &s.author, "Weg").await;
    sqlx::query("UPDATE message SET body = NULL, deleted_at = now() WHERE id = $1")
        .bind(deleted)
        .execute(&pool)
        .await
        .unwrap();

    for (message, reason) in [(own, "own"), (system, "system"), (deleted, "deleted")] {
        let error = report(&s.frame, &s.reporter, message, "Grund", Run::Apply)
            .await
            .unwrap_err();
        assert_refused(&error, "message", reason);
    }
    assert_eq!(count(&pool, "message_report").await, 0);
    assert_eq!(count(&pool, "history").await, 0);
}

#[sqlx::test]
async fn rules_come_before_the_reason_and_the_reason_is_checked_last(pool: PgPool) {
    let s = scene(&pool).await;
    let own = say(&pool, s.appointment, &s.reporter, "Mein Text").await;

    let error = report(&s.frame, &s.reporter, own, "", Run::Apply)
        .await
        .unwrap_err();
    assert_refused(&error, "message", "own");
    let error = report(&s.frame, &s.reporter, s.message, " \t ", Run::Apply)
        .await
        .unwrap_err();
    assert_refused(&error, "reason", "empty");
}

#[sqlx::test]
async fn reason_limit_counts_unicode_characters(pool: PgPool) {
    let s = scene(&pool).await;
    for (unit, count_of_units) in [("a", 500), ("ä", 500), ("😀", 500)] {
        let message = say(&pool, s.appointment, &s.author, "Text").await;
        let reason = unit.repeat(count_of_units);
        report(&s.frame, &s.reporter, message, &reason, Run::Apply)
            .await
            .unwrap();
        let stored: String =
            sqlx::query_scalar("SELECT reason FROM message_report WHERE message_id = $1")
                .bind(message)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(stored, reason);

        let message = say(&pool, s.appointment, &s.author, "Text").await;
        let error = report(
            &s.frame,
            &s.reporter,
            message,
            &unit.repeat(count_of_units + 1),
            Run::Apply,
        )
        .await
        .unwrap_err();
        assert_refused(&error, "reason", "too_long");
        assert_eq!(error["params"]["max"], "500");
    }
}

#[sqlx::test]
async fn unknown_message_non_member_and_deleted_appointment_or_team_are_not_found(pool: PgPool) {
    let s = scene(&pool).await;
    let outsider = person(&s.frame).await;
    let other_team = insert_team(&pool, "Band", None).await;
    let other_appointment = insert_past_appointment(&pool, other_team).await;
    let alone = say(&pool, other_appointment, &s.author, "Fremd").await;
    let doomed_team = insert_team(&pool, "Weg", None).await;
    join(&pool, &s.reporter, doomed_team).await;
    let doomed_appointment = insert_past_appointment(&pool, doomed_team).await;
    let in_doomed_team = say(&pool, doomed_appointment, &s.author, "Team weg").await;
    let gone_appointment_team = insert_team(&pool, "Termin weg", None).await;
    join(&pool, &s.reporter, gone_appointment_team).await;
    let gone_appointment = insert_past_appointment(&pool, gone_appointment_team).await;
    let in_gone_appointment = say(&pool, gone_appointment, &s.author, "Termin weg").await;
    for (name, params) in [
        ("team.delete", json!({ "team_id": doomed_team })),
        ("appointment.delete", json!({ "id": gone_appointment })),
    ] {
        s.frame
            .execute(&s.reporter, name, params, Uuid::new_v4(), Run::Apply)
            .await
            .unwrap();
    }

    let cases = [
        ("unknown", &s.reporter, Uuid::new_v4()),
        ("non-member", &outsider, s.message),
        ("other team", &s.reporter, alone),
        ("deleted team", &s.reporter, in_doomed_team),
        ("deleted appointment", &s.reporter, in_gone_appointment),
    ];
    for (label, caller, message) in cases {
        let error = report(&s.frame, caller, message, "Grund", Run::Apply)
            .await
            .unwrap_err();
        assert_not_found(&error);
        assert_eq!(count(&pool, "message_report").await, 0, "{label}");
    }
}

#[sqlx::test]
async fn a_non_member_gets_not_found_even_for_a_bad_reason_or_own_message(pool: PgPool) {
    let s = scene(&pool).await;
    let outsider = person(&s.frame).await;

    for reason in ["", "Grund"] {
        let error = report(&s.frame, &outsider, s.message, reason, Run::Apply)
            .await
            .unwrap_err();
        assert_not_found(&error);
    }
}

#[sqlx::test]
async fn members_of_a_sub_team_may_report(pool: PgPool) {
    let s = scene(&pool).await;
    let child = insert_team(&pool, "Kinder", Some(s.team)).await;
    let guest = person(&s.frame).await;
    join(&pool, &guest, child).await;

    // Mitglied eines Unter-Teams gehört zum Team des Termins (M-002), nicht umgekehrt.
    let result = report(&s.frame, &guest, s.message, "Grund", Run::Apply).await;
    assert!(result.is_ok());
}

#[sqlx::test]
async fn reporting_twice_is_idempotent(pool: PgPool) {
    let s = scene(&pool).await;
    report(&s.frame, &s.reporter, s.message, "Erster Grund", Run::Apply)
        .await
        .unwrap();
    let history = count(&pool, "history").await;

    let again = report(
        &s.frame,
        &s.reporter,
        s.message,
        "Anderer Grund",
        Run::Apply,
    )
    .await
    .unwrap();

    assert_eq!(again, json!({ "reported": true, "already_reported": true }));
    assert_eq!(count(&pool, "message_report").await, 1);
    assert_eq!(count(&pool, "history").await, history);
    let reason: String = sqlx::query_scalar("SELECT reason FROM message_report")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(reason, "Erster Grund");
}

#[sqlx::test]
async fn two_reporters_of_the_same_message_each_get_a_report(pool: PgPool) {
    let s = scene(&pool).await;
    let second = person(&s.frame).await;
    join(&pool, &second, s.team).await;

    for caller in [&s.reporter, &second] {
        let result = report(&s.frame, caller, s.message, "Grund", Run::Apply)
            .await
            .unwrap();
        assert_eq!(result["already_reported"], false);
    }

    assert_eq!(count(&pool, "message_report").await, 2);
}

#[sqlx::test]
async fn history_names_the_message_without_reason_or_text_and_nothing_else_happens(pool: PgPool) {
    let s = scene(&pool).await;

    report(
        &s.frame,
        &s.reporter,
        s.message,
        "Geheimer Grund",
        Run::Apply,
    )
    .await
    .unwrap();

    let (action, kind, id, actor): (String, String, Uuid, Uuid) =
        sqlx::query_as("SELECT action, object_kind, object_id, actor FROM history")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(action, "message.report");
    assert_eq!(kind, "message");
    assert_eq!(id, s.message);
    assert_eq!(actor, s.reporter.id().uuid());
    let stored = sqlx::query_scalar::<_, String>("SELECT row_to_json(history)::text FROM history")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(!stored.contains("Geheimer Grund") && !stored.contains("Ein Text"));
    assert_eq!(count(&pool, "outbox").await, 0);
    assert_eq!(count(&pool, "notification").await, 0);
    let (deleted, body): (bool, Option<String>) =
        sqlx::query_as("SELECT deleted_at IS NOT NULL, body FROM message WHERE id = $1")
            .bind(s.message)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(!deleted);
    assert_eq!(body.as_deref(), Some("Ein Text"));
}

#[sqlx::test]
async fn dry_run_writes_nothing(pool: PgPool) {
    let s = scene(&pool).await;

    let result = report(&s.frame, &s.reporter, s.message, "Grund", Run::DryRun)
        .await
        .unwrap();

    assert_eq!(
        result,
        json!({ "reported": true, "already_reported": false })
    );
    assert_eq!(count(&pool, "message_report").await, 0);
    assert_eq!(count(&pool, "history").await, 0);
}

#[sqlx::test]
async fn a_refused_report_leaves_nothing_behind(pool: PgPool) {
    let s = scene(&pool).await;

    let error = report(
        &s.frame,
        &s.reporter,
        s.message,
        &"x".repeat(501),
        Run::Apply,
    )
    .await
    .unwrap_err();

    assert_refused(&error, "reason", "too_long");
    assert_eq!(count(&pool, "message_report").await, 0);
    assert_eq!(count(&pool, "history").await, 0);
}

#[sqlx::test]
async fn concurrent_report_and_team_delete_end_consistently(pool: PgPool) {
    for round in 0..5 {
        let s = scene(&pool).await;
        let (reported, deleted) = tokio::join!(
            report(&s.frame, &s.reporter, s.message, "Grund", Run::Apply),
            s.frame.execute(
                &s.reporter,
                "team.delete",
                json!({ "team_id": s.team }),
                Uuid::new_v4(),
                Run::Apply
            ),
        );

        deleted.unwrap_or_else(|error| panic!("round {round}: {error:?}"));
        let stored: i64 =
            sqlx::query_scalar("SELECT count(*) FROM message_report WHERE message_id = $1")
                .bind(s.message)
                .fetch_one(&pool)
                .await
                .unwrap();
        match reported {
            Ok(_) => assert_eq!(stored, 1, "round {round}"),
            Err(error) => {
                assert_not_found(&error);
                assert_eq!(stored, 0, "round {round}");
            }
        }
    }
}

#[test]
fn operation_schema_snapshot() {
    let operations = Frame::describe();
    let report = operations
        .as_array()
        .unwrap()
        .iter()
        .find(|operation| operation["name"] == "message.report")
        .unwrap();
    insta::assert_json_snapshot!(report);
}
