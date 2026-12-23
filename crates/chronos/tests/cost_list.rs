//! Operation `cost.list` (#324) über den Rahmen gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use chronos_core::{ActorKind, Environment, ErrorCode, Frame, Principal, Run};
// Bindet `chronos-domain` ein, damit die Operation im Verzeichnis der Operationen steht.
use chronos_domain as _;
use serde_json::{Value, json};
use sqlx::PgPool;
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
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO cost_item (person_id, team_id, trigger_name, correlation_id, provider, \
         unit, quantity, amount_micro_eur, outcome, occurred_at) \
         VALUES ($1, $2, 'appointment.created', $3, $4, 'email', 2, $5, $6, $7::timestamptz) \
         RETURNING id",
    )
    .bind(attribution.0)
    .bind(attribution.1)
    .bind(Uuid::new_v4())
    .bind(provider)
    .bind(micro_eur)
    .bind(outcome)
    .bind(occurred_at)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn list(frame: &Frame, caller: &Principal, params: Value) -> Result<Value, Value> {
    frame
        .execute(caller, "cost.list", params, Uuid::new_v4(), Run::Apply)
        .await
        .map(|outcome| outcome.result)
        .map_err(|error| serde_json::to_value(error).unwrap())
}

fn period() -> Value {
    json!({ "from": "2027-01-01T00:00:00Z", "to": "2027-02-01T00:00:00Z" })
}

fn with(mut params: Value, changes: Value) -> Value {
    for (key, value) in changes.as_object().unwrap() {
        params[key] = value.clone();
    }
    params
}

fn ids(page: &Value) -> Vec<String> {
    page["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["id"].as_str().unwrap().to_owned())
        .collect()
}

#[sqlx::test]
async fn an_item_carries_all_fields(pool: PgPool) {
    let (frame, operator) = operator(&pool).await;
    let person = Uuid::new_v4();
    let id = insert(
        &pool,
        (Some(person), None),
        "mail",
        1_234,
        "failed",
        "2027-01-05T10:00:00.123456Z",
    )
    .await;

    let page = list(&frame, &operator, period()).await.unwrap();

    let item = &page["items"][0];
    assert_eq!(item["id"], json!(id));
    assert_eq!(
        item["attribution"],
        json!({ "kind": "person", "id": person })
    );
    assert_eq!(item["trigger_name"], "appointment.created");
    assert!(item["correlation_id"].is_string());
    assert_eq!(item["provider"], "mail");
    assert_eq!(item["unit"], "email");
    assert_eq!(item["quantity"], 2);
    assert_eq!(item["amount_micro_eur"], 1_234);
    assert_eq!(item["outcome"], "failed");
    assert_eq!(item["occurred_at"], "2027-01-05T10:00:00.123456Z");
    assert_eq!(page["next_cursor"], Value::Null);
}

#[sqlx::test]
async fn filters_narrow_by_person_team_period_and_provider(pool: PgPool) {
    let (frame, operator) = operator(&pool).await;
    let person = Uuid::new_v4();
    let team = Uuid::new_v4();
    let person_mail = insert(
        &pool,
        (Some(person), None),
        "mail",
        1,
        "succeeded",
        "2027-01-05T10:00:00Z",
    )
    .await;
    let person_push = insert(
        &pool,
        (Some(person), None),
        "push",
        2,
        "succeeded",
        "2027-01-06T10:00:00Z",
    )
    .await;
    let team_mail = insert(
        &pool,
        (None, Some(team)),
        "mail",
        3,
        "succeeded",
        "2027-01-07T10:00:00Z",
    )
    .await;
    insert(
        &pool,
        (Some(person), None),
        "mail",
        4,
        "succeeded",
        "2027-02-01T00:00:00Z",
    )
    .await;
    insert(
        &pool,
        (Some(person), None),
        "mail",
        5,
        "succeeded",
        "2026-12-31T23:59:59Z",
    )
    .await;

    let all = list(&frame, &operator, period()).await.unwrap();
    assert_eq!(
        ids(&all),
        [team_mail, person_push, person_mail].map(|id| id.to_string())
    );

    let by_person = with(period(), json!({ "kind": "person", "id": person }));
    let page = list(&frame, &operator, by_person.clone()).await.unwrap();
    assert_eq!(
        ids(&page),
        [person_push, person_mail].map(|id| id.to_string())
    );

    let by_team = with(period(), json!({ "kind": "team", "id": team }));
    let page = list(&frame, &operator, by_team).await.unwrap();
    assert_eq!(ids(&page), [team_mail.to_string()]);

    let by_person_and_provider = with(by_person, json!({ "provider": "mail" }));
    let page = list(&frame, &operator, by_person_and_provider)
        .await
        .unwrap();
    assert_eq!(ids(&page), [person_mail.to_string()]);

    // Eine Person-Kennung als Team gefiltert findet nichts.
    let wrong_kind = with(period(), json!({ "kind": "team", "id": person }));
    assert!(ids(&list(&frame, &operator, wrong_kind).await.unwrap()).is_empty());
}

#[sqlx::test]
async fn paging_has_no_duplicates_and_no_gaps_even_with_equal_timestamps(pool: PgPool) {
    let (frame, operator) = operator(&pool).await;
    let person = Uuid::new_v4();
    let mut inserted = Vec::new();
    // Sieben Posten, davon vier mit demselben Zeitpunkt: die Seitengrenze fällt mitten hinein.
    for (index, at) in [
        "2027-01-05T10:00:00Z",
        "2027-01-05T10:00:00Z",
        "2027-01-05T10:00:00Z",
        "2027-01-05T10:00:00Z",
        "2027-01-06T10:00:00Z",
        "2027-01-07T10:00:00.000001Z",
        "2027-01-07T10:00:00Z",
    ]
    .into_iter()
    .enumerate()
    {
        let id = insert(
            &pool,
            (Some(person), None),
            "mail",
            index as i64,
            "succeeded",
            at,
        )
        .await;
        inserted.push(id.to_string());
    }

    let mut seen = Vec::new();
    let mut cursor = Value::Null;
    let mut pages = 0;
    loop {
        let params = with(period(), json!({ "limit": 3, "cursor": cursor }));
        let page = list(&frame, &operator, params).await.unwrap();
        pages += 1;
        seen.extend(ids(&page));
        cursor = page["next_cursor"].clone();
        if cursor.is_null() {
            break;
        }
        assert_eq!(ids(&page).len(), 3);
    }

    assert_eq!(pages, 3);
    let mut sorted_seen = seen.clone();
    sorted_seen.sort();
    sorted_seen.dedup();
    assert_eq!(sorted_seen.len(), 7, "duplicates in {seen:?}");
    inserted.sort();
    assert_eq!(sorted_seen, inserted, "gaps");
    let expected: Vec<Uuid> =
        sqlx::query_scalar("SELECT id FROM cost_item ORDER BY occurred_at DESC, id DESC")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(
        seen,
        expected.iter().map(Uuid::to_string).collect::<Vec<_>>()
    );
}

#[sqlx::test]
async fn a_page_exactly_as_large_as_the_rest_has_no_next_cursor(pool: PgPool) {
    let (frame, operator) = operator(&pool).await;
    for index in 0..3 {
        insert(
            &pool,
            (Some(Uuid::new_v4()), None),
            "mail",
            index,
            "succeeded",
            "2027-01-05T10:00:00Z",
        )
        .await;
    }

    let page = list(&frame, &operator, with(period(), json!({ "limit": 3 })))
        .await
        .unwrap();

    assert_eq!(ids(&page).len(), 3);
    assert_eq!(page["next_cursor"], Value::Null);
}

#[sqlx::test]
async fn the_default_page_has_fifty_items(pool: PgPool) {
    let (frame, operator) = operator(&pool).await;
    sqlx::query(
        "INSERT INTO cost_item (person_id, trigger_name, correlation_id, provider, unit, \
         quantity, amount_micro_eur, outcome, occurred_at) \
         SELECT gen_random_uuid(), 't', gen_random_uuid(), 'mail', 'email', 1, 1, 'succeeded', \
                '2027-01-05T10:00:00Z'::timestamptz + n * interval '1 second' \
         FROM generate_series(1, 51) AS n",
    )
    .execute(&pool)
    .await
    .unwrap();

    let page = list(&frame, &operator, period()).await.unwrap();

    assert_eq!(ids(&page).len(), 50);
    assert!(page["next_cursor"].is_object());
}

#[sqlx::test]
async fn invalid_parameters_are_validation_errors_with_the_field(pool: PgPool) {
    let (frame, operator) = operator(&pool).await;
    let id = Uuid::new_v4();
    let cases = [
        (
            json!({ "from": "2027-02-01T00:00:00Z", "to": "2027-01-01T00:00:00Z" }),
            "to",
        ),
        (
            json!({ "from": "gestern", "to": "2027-01-01T00:00:00Z" }),
            "from",
        ),
        (with(period(), json!({ "limit": 0 })), "limit"),
        (with(period(), json!({ "limit": 201 })), "limit"),
        (with(period(), json!({ "kind": "team" })), "id"),
        (with(period(), json!({ "id": id })), "kind"),
        (
            with(
                period(),
                json!({ "cursor": { "occurred_at": "gestern", "id": id } }),
            ),
            "cursor",
        ),
    ];
    for (params, field) in cases {
        let error = list(&frame, &operator, params.clone()).await.unwrap_err();
        assert_eq!(error["code"], "validation_error", "{params}");
        assert_eq!(error["params"]["field"], field, "{params}");
    }
}

#[sqlx::test]
async fn everyone_but_the_operator_gets_not_found(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let person = frame.test_actor(ActorKind::Person).await.unwrap();
    let guest = frame.test_actor(ActorKind::Guest).await.unwrap();
    for actor in [person, guest, frame.rule_principal()] {
        let error = frame
            .execute(&actor, "cost.list", period(), Uuid::new_v4(), Run::Apply)
            .await
            .unwrap_err();
        assert_eq!(error.code, ErrorCode::NotFound);
    }
}

#[test]
fn operation_schema_snapshot() {
    let operations = Frame::describe();
    let operation = operations
        .as_array()
        .unwrap()
        .iter()
        .find(|operation| operation["name"] == "cost.list")
        .unwrap();
    insta::assert_json_snapshot!(operation);
}
