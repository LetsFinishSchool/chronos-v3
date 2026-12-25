//! Operation `cost.summary` (#322) über den Rahmen und über HTTP gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use chronos_core::{ActorKind, Environment, ErrorCode, Frame, Principal, Run};
// Bindet `chronos-domain` ein, damit die Operation im Verzeichnis der Operationen steht.
use chronos_domain as _;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

async fn operator(pool: &PgPool) -> (Frame, Principal) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let operator = frame.test_operator().await.unwrap();
    (frame, operator)
}

async fn insert(
    pool: &PgPool,
    attribution: (Option<Uuid>, Option<Uuid>),
    provider: &str,
    micro_eur: i64,
    outcome: &str,
    occurred_at: &str,
) {
    sqlx::query(
        "INSERT INTO cost_item (person_id, team_id, trigger_name, correlation_id, provider, \
         unit, quantity, amount_micro_eur, outcome, occurred_at) \
         VALUES ($1, $2, 'appointment.created', $3, $4, 'email', 1, $5, $6, $7::timestamptz)",
    )
    .bind(attribution.0)
    .bind(attribution.1)
    .bind(Uuid::new_v4())
    .bind(provider)
    .bind(micro_eur)
    .bind(outcome)
    .bind(occurred_at)
    .execute(pool)
    .await
    .unwrap();
}

async fn summary(frame: &Frame, caller: &Principal, params: Value) -> Result<Value, Value> {
    frame
        .execute(caller, "cost.summary", params, Uuid::new_v4(), Run::Apply)
        .await
        .map(|outcome| outcome.result)
        .map_err(|error| serde_json::to_value(error).unwrap())
}

fn period() -> Value {
    json!({ "from": "2027-01-01T00:00:00Z", "to": "2027-02-01T00:00:00Z" })
}

#[sqlx::test]
async fn sums_per_person_and_per_team_separately_inside_the_period_only(pool: PgPool) {
    let (frame, operator) = operator(&pool).await;
    let person = Uuid::new_v4();
    let team = Uuid::new_v4();
    insert(
        &pool,
        (Some(person), None),
        "mail",
        300,
        "succeeded",
        "2027-01-05T10:00:00Z",
    )
    .await;
    insert(
        &pool,
        (Some(person), None),
        "mail",
        200,
        "succeeded",
        "2027-01-31T23:59:59Z",
    )
    .await;
    insert(
        &pool,
        (None, Some(team)),
        "mail",
        1_000,
        "succeeded",
        "2027-01-01T00:00:00Z",
    )
    .await;
    // Obergrenze ist ausgeschlossen, Untergrenze eingeschlossen.
    insert(
        &pool,
        (Some(person), None),
        "mail",
        7,
        "succeeded",
        "2027-02-01T00:00:00Z",
    )
    .await;
    insert(
        &pool,
        (Some(person), None),
        "mail",
        9,
        "succeeded",
        "2026-12-31T23:59:59Z",
    )
    .await;

    let result = summary(&frame, &operator, period()).await.unwrap();

    assert_eq!(
        result,
        json!({
            "lines": [
                { "kind": "team", "id": team, "count": 1, "total_micro_eur": 1000 },
                { "kind": "person", "id": person, "count": 2, "total_micro_eur": 500 },
            ],
            "total_micro_eur": 1500,
        })
    );
}

#[sqlx::test]
async fn failed_items_count_and_the_provider_filter_narrows(pool: PgPool) {
    let (frame, operator) = operator(&pool).await;
    let person = Uuid::new_v4();
    insert(
        &pool,
        (Some(person), None),
        "mail",
        10,
        "failed",
        "2027-01-05T10:00:00Z",
    )
    .await;
    insert(
        &pool,
        (Some(person), None),
        "push",
        5,
        "succeeded",
        "2027-01-06T10:00:00Z",
    )
    .await;

    let all = summary(&frame, &operator, period()).await.unwrap();
    assert_eq!(all["lines"][0]["count"], 2);
    assert_eq!(all["total_micro_eur"], 15);

    let mut params = period();
    params["provider"] = json!("mail");
    let mail = summary(&frame, &operator, params).await.unwrap();
    assert_eq!(mail["lines"][0]["count"], 1);
    assert_eq!(mail["total_micro_eur"], 10);
}

#[sqlx::test]
async fn amounts_below_one_cent_add_up_exactly(pool: PgPool) {
    let (frame, operator) = operator(&pool).await;
    let person = Uuid::new_v4();
    let team = Uuid::new_v4();
    for _ in 0..3 {
        insert(
            &pool,
            (Some(person), None),
            "mail",
            3,
            "succeeded",
            "2027-01-05T10:00:00Z",
        )
        .await;
    }
    insert(
        &pool,
        (None, Some(team)),
        "mail",
        4_999,
        "succeeded",
        "2027-01-05T10:00:00Z",
    )
    .await;

    let result = summary(&frame, &operator, period()).await.unwrap();

    let line_sum: i64 = result["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|line| line["total_micro_eur"].as_i64().unwrap())
        .sum();
    assert_eq!(line_sum, 5_008);
    assert_eq!(result["total_micro_eur"], 5_008);
    assert_eq!(result["lines"][1]["total_micro_eur"], 9);
}

#[sqlx::test]
async fn an_empty_period_gives_an_empty_list_and_zero(pool: PgPool) {
    let (frame, operator) = operator(&pool).await;
    insert(
        &pool,
        (Some(Uuid::new_v4()), None),
        "mail",
        1,
        "succeeded",
        "2028-01-01T00:00:00Z",
    )
    .await;

    let result = summary(&frame, &operator, period()).await.unwrap();

    assert_eq!(result, json!({ "lines": [], "total_micro_eur": 0 }));
    let empty = json!({ "from": "2027-01-01T00:00:00Z", "to": "2027-01-01T00:00:00Z" });
    assert_eq!(
        summary(&frame, &operator, empty).await.unwrap()["total_micro_eur"],
        0
    );
}

#[sqlx::test]
async fn to_before_from_and_unparsable_times_are_validation_errors(pool: PgPool) {
    let (frame, operator) = operator(&pool).await;

    let reversed = json!({ "from": "2027-02-01T00:00:00Z", "to": "2027-01-01T00:00:00Z" });
    let error = summary(&frame, &operator, reversed).await.unwrap_err();
    assert_eq!(error["code"], "validation_error");
    assert_eq!(error["params"]["field"], "to");

    let garbage = json!({ "from": "gestern", "to": "2027-01-01T00:00:00Z" });
    let error = summary(&frame, &operator, garbage).await.unwrap_err();
    assert_eq!(error["code"], "validation_error");
    assert_eq!(error["params"]["field"], "from");
}

#[sqlx::test]
async fn a_sum_beyond_bigint_is_internal_not_wrapped(pool: PgPool) {
    let (frame, operator) = operator(&pool).await;
    let person = Uuid::new_v4();
    for _ in 0..2 {
        insert(
            &pool,
            (Some(person), None),
            "mail",
            i64::MAX,
            "succeeded",
            "2027-01-05T10:00:00Z",
        )
        .await;
    }

    let error = summary(&frame, &operator, period()).await.unwrap_err();

    assert_eq!(error["code"], "internal");
}

#[sqlx::test]
async fn a_total_beyond_bigint_over_several_lines_is_internal(pool: PgPool) {
    let (frame, operator) = operator(&pool).await;
    for _ in 0..2 {
        insert(
            &pool,
            (Some(Uuid::new_v4()), None),
            "mail",
            i64::MAX,
            "succeeded",
            "2027-01-05T10:00:00Z",
        )
        .await;
    }

    let error = summary(&frame, &operator, period()).await.unwrap_err();

    assert_eq!(error["code"], "internal");
}

#[sqlx::test]
async fn everyone_but_the_operator_gets_not_found(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let guest = frame.test_actor(ActorKind::Guest).await.unwrap();
    for actor in [person, guest, frame.rule_principal()] {
        let error = frame
            .execute(&actor, "cost.summary", period(), Uuid::new_v4(), Run::Apply)
            .await
            .unwrap_err();
        assert_eq!(error.code, ErrorCode::NotFound);
    }
}

async fn http(environment: Environment, pool: &PgPool) -> (StatusCode, Value) {
    let app = chronos_web::router(
        std::path::Path::new("/nonexistent-frontend"),
        Frame::new(pool.clone(), environment),
        None,
        chronos_core::guest::GuestStore::new(pool.clone()),
        chronos_web::Instance::default(),
    );
    let request = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/operations/cost.summary")
        .header("content-type", "application/json")
        .body(Body::from(period().to_string()))
        .unwrap();
    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, serde_json::from_slice(&body).unwrap())
}

#[sqlx::test]
async fn over_http_a_signed_in_non_operator_gets_404(pool: PgPool) {
    let (status, body) = http(Environment::Test, &pool).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["code"], "not_found");
}

#[sqlx::test]
async fn over_http_without_a_session_the_request_is_401(pool: PgPool) {
    let (status, body) = http(Environment::Production, &pool).await;

    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["code"], "unauthenticated");
}

#[test]
fn operation_schema_snapshot() {
    let operations = Frame::describe();
    let summary = operations
        .as_array()
        .unwrap()
        .iter()
        .find(|operation| operation["name"] == "cost.summary")
        .unwrap();
    insta::assert_json_snapshot!(summary);
}
