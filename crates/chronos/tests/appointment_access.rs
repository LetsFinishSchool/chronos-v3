//! Termin-Zugang einer Person (#531) gegen echtes PostgreSQL: Tabelle, Abfrage und die
//! Operationen, die ihn berücksichtigen.
//! Voraussetzung: `DATABASE_URL` und `DATABASE_URL_APP`.

use chronos_core::{ActorKind, Environment, Frame, Principal, Run};
use chronos_domain::appointments::{
    AppointmentId, grant_appointment_access, has_appointment_access,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

struct Setup {
    pool: PgPool,
    frame: Frame,
    /// Konto mit Termin-Zugang, kein Mitglied.
    holder: Principal,
    team: Uuid,
    appointment: Uuid,
}

async fn setup(pool: PgPool) -> Setup {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let holder = frame.test_actor(ActorKind::Person).await.unwrap();
    let team = insert_team(&pool, "Jugendchor").await;
    let appointment = insert_appointment(&pool, team, "1 day", "2 days").await;
    grant(&pool, &holder, appointment).await;
    Setup {
        pool,
        frame,
        holder,
        team,
        appointment,
    }
}

async fn insert_team(pool: &PgPool, name: &str) -> Uuid {
    sqlx::query_scalar("INSERT INTO team (name) VALUES ($1) RETURNING id")
        .bind(name)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Ein Treffen mit Beginn und Ende relativ zu jetzt (PostgreSQL-Intervalle, auch negativ).
async fn insert_appointment(pool: &PgPool, team: Uuid, starts: &str, ends: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO appointment (team_id, kind, title, starts_at, ends_at, time_zone) \
         VALUES ($1, 'meeting', 'Probe', now() + $2::interval, now() + $3::interval, \
                 'Europe/Berlin') RETURNING id",
    )
    .bind(team)
    .bind(starts)
    .bind(ends)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn grant(pool: &PgPool, person: &Principal, appointment: Uuid) {
    let mut connection = pool.acquire().await.unwrap();
    grant_appointment_access(
        &mut connection,
        person.id(),
        AppointmentId::new(appointment),
    )
    .await
    .unwrap();
}

async fn has_access(pool: &PgPool, person: &Principal, appointment: Uuid) -> bool {
    let mut connection = pool.acquire().await.unwrap();
    has_appointment_access(
        &mut connection,
        person.id(),
        AppointmentId::new(appointment),
    )
    .await
    .unwrap()
}

#[sqlx::test]
async fn access_is_valid_for_the_one_appointment_only(pool: PgPool) {
    let s = setup(pool).await;
    let other = insert_appointment(&s.pool, s.team, "3 days", "4 days").await;
    let stranger = s.frame.test_actor(ActorKind::Person).await.unwrap();

    assert!(has_access(&s.pool, &s.holder, s.appointment).await);
    assert!(!has_access(&s.pool, &s.holder, other).await);
    assert!(!has_access(&s.pool, &stranger, s.appointment).await);
}

#[sqlx::test]
async fn granting_twice_keeps_one_row(pool: PgPool) {
    let s = setup(pool).await;
    grant(&s.pool, &s.holder, s.appointment).await;
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM appointment_access")
        .fetch_one(&s.pool)
        .await
        .unwrap();
    assert_eq!(rows, 1);
}

async fn call(
    s: &Setup,
    caller: &Principal,
    operation: &str,
    params: Value,
) -> Result<Value, Value> {
    s.frame
        .execute(caller, operation, params, Uuid::new_v4(), Run::Apply)
        .await
        .map(|outcome| outcome.result)
        .map_err(|error| serde_json::to_value(error).unwrap())
}

fn code(error: &Value) -> &str {
    error["code"].as_str().unwrap()
}

#[sqlx::test]
async fn holder_reads_the_appointment_page(pool: PgPool) {
    let s = setup(pool).await;
    let detail = call(
        &s,
        &s.holder,
        "appointment.get",
        json!({ "id": s.appointment }),
    )
    .await
    .unwrap();
    assert_eq!(detail["id"], json!(s.appointment));
    assert_eq!(detail["title"], "Probe");
}

#[sqlx::test]
async fn another_appointment_of_the_same_team_stays_hidden(pool: PgPool) {
    let s = setup(pool).await;
    let other = insert_appointment(&s.pool, s.team, "3 days", "4 days").await;
    let error = call(&s, &s.holder, "appointment.get", json!({ "id": other }))
        .await
        .unwrap_err();
    assert_eq!(code(&error), "not_found");
}

#[sqlx::test]
async fn holder_cannot_change_cancel_or_delete_the_appointment_nor_use_the_team(pool: PgPool) {
    let s = setup(pool).await;
    let id = s.appointment;
    let attempts = [
        ("appointment.update", json!({ "id": id, "title": "Neu" })),
        ("appointment.cancel", json!({ "id": id })),
        ("appointment.delete", json!({ "id": id })),
        ("team.members", json!({ "team_id": s.team })),
        ("team.rename", json!({ "team_id": s.team, "name": "Neu" })),
        ("team.delete", json!({ "team_id": s.team })),
        ("appointment.list", json!({})),
    ];
    for (operation, params) in attempts {
        match call(&s, &s.holder, operation, params).await {
            Err(error) => assert_eq!(code(&error), "not_found", "{operation}"),
            Ok(result) => assert!(
                result.to_string().find("Probe").is_none(),
                "{operation} showed the appointment: {result}"
            ),
        }
    }
    let (title, status): (String, String) =
        sqlx::query_as("SELECT title, status FROM appointment WHERE id = $1")
            .bind(id)
            .fetch_one(&s.pool)
            .await
            .unwrap();
    assert_eq!((title.as_str(), status.as_str()), ("Probe", "planned"));
}

async fn stored_status(s: &Setup, appointment: Uuid, person: &Principal) -> Option<String> {
    sqlx::query_scalar("SELECT status FROM response WHERE appointment_id = $1 AND person_id = $2")
        .bind(appointment)
        .bind(person.id().uuid())
        .fetch_optional(&s.pool)
        .await
        .unwrap()
}

#[sqlx::test]
async fn holder_sets_and_changes_the_own_response_without_becoming_a_member(pool: PgPool) {
    let s = setup(pool).await;
    for status in ["accepted", "declined"] {
        let result = call(
            &s,
            &s.holder,
            "response.set",
            json!({ "appointment_id": s.appointment, "status": status }),
        )
        .await
        .unwrap();
        assert_eq!(result["status"], status);
        assert_eq!(
            stored_status(&s, s.appointment, &s.holder).await.as_deref(),
            Some(status)
        );
    }
    let memberships: i64 =
        sqlx::query_scalar("SELECT count(*) FROM membership WHERE person_id = $1")
            .bind(s.holder.id().uuid())
            .fetch_one(&s.pool)
            .await
            .unwrap();
    assert_eq!(memberships, 0);
}

#[sqlx::test]
async fn holder_cannot_respond_to_another_appointment(pool: PgPool) {
    let s = setup(pool).await;
    let other = insert_appointment(&s.pool, s.team, "3 days", "4 days").await;
    let error = call(
        &s,
        &s.holder,
        "response.set",
        json!({ "appointment_id": other, "status": "accepted" }),
    )
    .await
    .unwrap_err();
    assert_eq!(code(&error), "not_found");
    assert_eq!(stored_status(&s, other, &s.holder).await, None);
}

#[sqlx::test]
async fn holder_reads_the_summary_but_is_not_counted_as_a_member(pool: PgPool) {
    let s = setup(pool).await;
    let member = s.frame.test_actor(ActorKind::Person).await.unwrap();
    sqlx::query("INSERT INTO membership (person_id, team_id) VALUES ($1, $2)")
        .bind(member.id().uuid())
        .bind(s.team)
        .execute(&s.pool)
        .await
        .unwrap();
    call(
        &s,
        &s.holder,
        "response.set",
        json!({ "appointment_id": s.appointment, "status": "accepted" }),
    )
    .await
    .unwrap();

    let summary = call(
        &s,
        &s.holder,
        "response.summary",
        json!({ "appointment_id": s.appointment }),
    )
    .await
    .unwrap();
    assert_eq!(summary["open"]["count"], 1);
    assert_eq!(
        summary["open"]["people"][0]["id"],
        json!(member.id().uuid())
    );
    assert_eq!(summary["accepted"]["count"], 0);
}

#[sqlx::test]
async fn holder_cannot_read_the_summary_of_another_appointment(pool: PgPool) {
    let s = setup(pool).await;
    let other = insert_appointment(&s.pool, s.team, "3 days", "4 days").await;
    let error = call(
        &s,
        &s.holder,
        "response.summary",
        json!({ "appointment_id": other }),
    )
    .await
    .unwrap_err();
    assert_eq!(code(&error), "not_found");
}

async fn can_read(s: &Setup, appointment: Uuid) -> bool {
    call(
        s,
        &s.holder,
        "appointment.get",
        json!({ "id": appointment }),
    )
    .await
    .is_ok()
}

#[sqlx::test]
async fn access_ends_30_days_after_the_appointment_end(pool: PgPool) {
    let s = setup(pool).await;
    let still = insert_appointment(&s.pool, s.team, "-40 days", "-29 days").await;
    let over = insert_appointment(&s.pool, s.team, "-40 days", "-31 days").await;
    grant(&s.pool, &s.holder, still).await;
    grant(&s.pool, &s.holder, over).await;

    assert!(can_read(&s, still).await);
    assert!(!can_read(&s, over).await);
    assert!(!has_access(&s.pool, &s.holder, over).await);
    let error = call(
        &s,
        &s.holder,
        "response.summary",
        json!({ "appointment_id": over }),
    )
    .await
    .unwrap_err();
    assert_eq!(code(&error), "not_found");
}

#[sqlx::test]
async fn access_follows_a_rescheduled_appointment(pool: PgPool) {
    let s = setup(pool).await;
    let over = insert_appointment(&s.pool, s.team, "-40 days", "-31 days").await;
    grant(&s.pool, &s.holder, over).await;
    assert!(!has_access(&s.pool, &s.holder, over).await);
    sqlx::query("UPDATE appointment SET ends_at = now() + interval '1 day' WHERE id = $1")
        .bind(over)
        .execute(&s.pool)
        .await
        .unwrap();
    assert!(has_access(&s.pool, &s.holder, over).await);
}

#[sqlx::test]
async fn access_ends_with_a_deleted_appointment_or_team_and_without_an_end(pool: PgPool) {
    let s = setup(pool).await;
    let deadline: Uuid = sqlx::query_scalar(
        "INSERT INTO appointment (team_id, kind, title, starts_at, time_zone) \
         VALUES ($1, 'deadline', 'Frist', now() + interval '1 day', 'Europe/Berlin') \
         RETURNING id",
    )
    .bind(s.team)
    .fetch_one(&s.pool)
    .await
    .unwrap();
    grant(&s.pool, &s.holder, deadline).await;
    assert!(!has_access(&s.pool, &s.holder, deadline).await);

    assert!(has_access(&s.pool, &s.holder, s.appointment).await);
    sqlx::query(
        "UPDATE team SET deleted_at = now(), deletion_group_id = gen_random_uuid() WHERE id = $1",
    )
    .bind(s.team)
    .execute(&s.pool)
    .await
    .unwrap();
    assert!(!has_access(&s.pool, &s.holder, s.appointment).await);
}

#[sqlx::test]
async fn purge_removes_the_access_with_the_appointment(pool: PgPool) {
    let s = setup(pool).await;
    sqlx::query(
        "UPDATE appointment SET deleted_at = now() - interval '31 days', \
         deletion_group_id = gen_random_uuid() WHERE id = $1",
    )
    .bind(s.appointment)
    .execute(&s.pool)
    .await
    .unwrap();
    s.frame
        .execute(
            &s.frame.rule_principal(),
            "team.purge_expired",
            json!({}),
            Uuid::new_v4(),
            Run::Apply,
        )
        .await
        .unwrap();
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM appointment_access")
        .fetch_one(&s.pool)
        .await
        .unwrap();
    assert_eq!(rows, 0);
}

#[sqlx::test]
async fn expired_access_or_deleted_team_refuses_a_response(pool: PgPool) {
    let s = setup(pool).await;
    // Der Zugang wird vor der Regel „Termin hat begonnen“ geprüft: `not_found` statt
    // `validation_error` zeigt, dass der Ablauf ablehnt.
    let over = insert_appointment(&s.pool, s.team, "-40 days", "-31 days").await;
    grant(&s.pool, &s.holder, over).await;
    let respond = |appointment: Uuid| {
        call(
            &s,
            &s.holder,
            "response.set",
            json!({ "appointment_id": appointment, "status": "accepted" }),
        )
    };
    assert_eq!(code(&respond(over).await.unwrap_err()), "not_found");

    sqlx::query(
        "UPDATE team SET deleted_at = now(), deletion_group_id = gen_random_uuid() WHERE id = $1",
    )
    .bind(s.team)
    .execute(&s.pool)
    .await
    .unwrap();
    assert_eq!(
        code(&respond(s.appointment).await.unwrap_err()),
        "not_found"
    );
    assert_eq!(stored_status(&s, s.appointment, &s.holder).await, None);
}
