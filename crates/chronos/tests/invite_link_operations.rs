//! Operationen `invite_link.create`, `invite_link.list` und `invite_link.revoke` (#444) gegen
//! echtes PostgreSQL. Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und
//! `DATABASE_URL_APP`.

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use chronos_core::invite_token::InviteToken;
use chronos_core::{ActorKind, Environment, ErrorCode, Frame, Principal, Run};
use chronos_domain::invite_links::find_valid;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

async fn frame_and_caller(pool: &PgPool) -> (Frame, Principal) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let caller = frame.test_actor(ActorKind::Person).await.unwrap();
    (frame, caller)
}

async fn insert_team(pool: &PgPool, name: &str, parent: Option<Uuid>) -> Uuid {
    sqlx::query_scalar("INSERT INTO team (name, parent_team_id) VALUES ($1, $2) RETURNING id")
        .bind(name)
        .bind(parent)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn insert_membership(pool: &PgPool, person: &Principal, team: Uuid) {
    sqlx::query("INSERT INTO membership (person_id, team_id) VALUES ($1, $2)")
        .bind(person.id().uuid())
        .bind(team)
        .execute(pool)
        .await
        .unwrap();
}

/// Ein Treffen mit Ende in zwei Tagen (`meeting`) oder eine Frist ohne Ende (`deadline`).
async fn insert_appointment(pool: &PgPool, team: Uuid, kind: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO appointment (team_id, kind, title, starts_at, ends_at, time_zone) \
         VALUES ($1, $2, 'Probe', now() + interval '1 day', \
                 CASE WHEN $2 = 'meeting' THEN now() + interval '2 days' END, 'Europe/Berlin') \
         RETURNING id",
    )
    .bind(team)
    .bind(kind)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn count_links(pool: &PgPool, revoked_only: bool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM invite_link WHERE NOT $1 OR revoked_at IS NOT NULL")
        .bind(revoked_only)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn count_history(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM history")
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn call(
    frame: &Frame,
    caller: &Principal,
    name: &str,
    params: Value,
) -> Result<Value, Value> {
    frame
        .execute(caller, name, params, Uuid::new_v4(), Run::Apply)
        .await
        .map(|outcome| outcome.result)
        .map_err(|error| serde_json::to_value(error).unwrap())
}

fn not_found() -> Value {
    json!({ "code": "not_found", "params": {} })
}

async fn create(frame: &Frame, caller: &Principal, params: Value) -> Result<Value, Value> {
    call(frame, caller, "invite_link.create", params).await
}

async fn is_valid_token(pool: &PgPool, token: &str) -> bool {
    let mut connection = pool.acquire().await.unwrap();
    find_valid(&mut connection, &InviteToken::from_fragment(token))
        .await
        .unwrap()
        .is_some()
}

#[sqlx::test]
async fn creates_a_team_link_with_hash_only_storage_history_and_event(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Jugendchor", None).await;
    insert_membership(&pool, &caller, team).await;

    let result = create(&frame, &caller, json!({ "team_id": team }))
        .await
        .unwrap();

    let token = result["token"].as_str().unwrap();
    assert_eq!(token.len(), 43);
    assert_eq!(result["kind"], "team");
    assert_eq!(result["path"], "/beitreten");
    assert_eq!(result["guests_only"], false);
    let id: Uuid = result["id"].as_str().unwrap().parse().unwrap();
    // Der Ablauf ist 30 Tage nach Anlage, als 720 Stunden gerechnet.
    let expires_ok: bool = sqlx::query_scalar(
        "SELECT expires_at = created_at + interval '720 hours' \
         AND expires_at = $2::timestamptz FROM invite_link WHERE id = $1",
    )
    .bind(id)
    .bind(result["expires_at"].as_str().unwrap())
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(expires_ok);
    let stored: (Vec<u8>, Uuid, Option<Uuid>) = sqlx::query_as(
        "SELECT token_hash, created_by, appointment_id FROM invite_link WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        stored,
        (
            InviteToken::from_fragment(token).hash().to_vec(),
            caller.id().uuid(),
            None
        )
    );
    assert!(is_valid_token(&pool, token).await);

    let history: (Uuid, String, String, Uuid) =
        sqlx::query_as("SELECT actor, action, object_kind, object_id FROM history")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        history,
        (
            caller.id().uuid(),
            "invite_link.create".to_owned(),
            "invite_link".to_owned(),
            id,
        )
    );
    let event: (String, Value) = sqlx::query_as("SELECT event, payload FROM outbox")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        event,
        (
            "invite_link.created".to_owned(),
            json!({ "id": id, "kind": "team", "target": { "team_id": team } }),
        )
    );
}

#[sqlx::test]
async fn the_token_appears_nowhere_but_in_the_create_response(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Chor", None).await;
    insert_membership(&pool, &caller, team).await;
    let appointment = insert_appointment(&pool, team, "meeting").await;
    let first = create(&frame, &caller, json!({ "team_id": team }))
        .await
        .unwrap();
    let second = create(&frame, &caller, json!({ "appointment_id": appointment }))
        .await
        .unwrap();
    let id = first["id"].as_str().unwrap();
    call(
        &frame,
        &caller,
        "invite_link.revoke",
        json!({ "link_id": id }),
    )
    .await
    .unwrap();
    let listed = call(
        &frame,
        &caller,
        "invite_link.list",
        json!({ "team_id": team }),
    )
    .await
    .unwrap();

    let everywhere: String = sqlx::query_scalar(
        "SELECT coalesce((SELECT string_agg(h::text, ' ') FROM history h), '') \
         || coalesce((SELECT string_agg(o::text, ' ') FROM outbox o), '') \
         || coalesce((SELECT string_agg(l::text, ' ') FROM invite_link l), '')",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    for created in [&first, &second] {
        let token = created["token"].as_str().unwrap();
        assert!(!everywhere.contains(token));
        assert!(!listed.to_string().contains(token));
    }
}

#[sqlx::test]
async fn creates_an_appointment_link_that_lasts_until_the_end_plus_30_days(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Chor", None).await;
    insert_membership(&pool, &caller, team).await;
    let appointment = insert_appointment(&pool, team, "meeting").await;

    let result = create(&frame, &caller, json!({ "appointment_id": appointment }))
        .await
        .unwrap();

    assert_eq!(result["kind"], "appointment");
    assert_eq!(result["path"], "/gast");
    assert_eq!(result["guests_only"], false);
    let expires_ok: bool = sqlx::query_scalar(
        "SELECT $2::timestamptz = ends_at + interval '720 hours' \
         FROM appointment WHERE id = $1",
    )
    .bind(appointment)
    .bind(result["expires_at"].as_str().unwrap())
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(expires_ok);
    let (team_id, expires_at): (Option<Uuid>, Option<String>) =
        sqlx::query_as("SELECT team_id, expires_at::text FROM invite_link")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!((team_id, expires_at), (None, None));
    assert!(is_valid_token(&pool, result["token"].as_str().unwrap()).await);
    let event: Value = sqlx::query_scalar("SELECT payload FROM outbox")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(event["target"], json!({ "appointment_id": appointment }));
}

#[sqlx::test]
async fn a_sub_team_link_is_guests_only_and_a_sub_team_member_may_not_create_for_the_parent(
    pool: PgPool,
) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let parent = insert_team(&pool, "Verein", None).await;
    let child = insert_team(&pool, "Jugend", Some(parent)).await;
    insert_membership(&pool, &caller, child).await;

    let for_child = create(&frame, &caller, json!({ "team_id": child }))
        .await
        .unwrap();
    let for_parent = create(&frame, &caller, json!({ "team_id": parent }))
        .await
        .unwrap_err();

    assert_eq!(for_child["guests_only"], true);
    assert_eq!(for_parent["code"], ErrorCode::NotFound.as_str());
}

#[sqlx::test]
async fn several_links_per_target_are_allowed_and_differ(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Chor", None).await;
    insert_membership(&pool, &caller, team).await;

    let first = create(&frame, &caller, json!({ "team_id": team }))
        .await
        .unwrap();
    let second = create(&frame, &caller, json!({ "team_id": team }))
        .await
        .unwrap();

    assert_ne!(first["id"], second["id"]);
    assert_ne!(first["token"], second["token"]);
    assert!(is_valid_token(&pool, first["token"].as_str().unwrap()).await);
    assert!(is_valid_token(&pool, second["token"].as_str().unwrap()).await);
}

#[sqlx::test]
async fn target_must_be_exactly_one(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Chor", None).await;
    insert_membership(&pool, &caller, team).await;
    let appointment = insert_appointment(&pool, team, "meeting").await;
    let invalid = json!({ "code": "invalid_params", "params": {} });

    for name in ["invite_link.create", "invite_link.list"] {
        for params in [
            json!({}),
            json!({ "team_id": team, "appointment_id": appointment }),
        ] {
            assert_eq!(
                call(&frame, &caller, name, params).await,
                Err(invalid.clone())
            );
        }
    }
    assert_eq!(count_links(&pool, false).await, 0);
}

#[sqlx::test]
async fn non_members_guests_and_unknown_or_deleted_targets_all_get_the_same_not_found(
    pool: PgPool,
) {
    let (frame, member) = frame_and_caller(&pool).await;
    let outsider = frame.test_actor(ActorKind::Person).await.unwrap();
    let guest = frame.test_actor(ActorKind::Guest).await.unwrap();
    let team = insert_team(&pool, "Chor", None).await;
    insert_membership(&pool, &member, team).await;
    insert_membership(&pool, &guest, team).await;
    let appointment = insert_appointment(&pool, team, "meeting").await;
    let deadline = insert_appointment(&pool, team, "deadline").await;
    let deleted_team = insert_team(&pool, "Weg", None).await;
    insert_membership(&pool, &member, deleted_team).await;
    call(
        &frame,
        &member,
        "team.delete",
        json!({ "team_id": deleted_team }),
    )
    .await
    .unwrap();
    let deleted_appointment = insert_appointment(&pool, team, "meeting").await;
    call(
        &frame,
        &member,
        "appointment.delete",
        json!({ "id": deleted_appointment }),
    )
    .await
    .unwrap();
    let existing = create(&frame, &member, json!({ "team_id": team }))
        .await
        .unwrap();

    for name in ["invite_link.create", "invite_link.list"] {
        for (caller, params) in [
            (&outsider, json!({ "team_id": team })),
            (&outsider, json!({ "appointment_id": appointment })),
            // Auch ein Termin, für den ein Mitglied einen Fachfehler bekäme.
            (&outsider, json!({ "appointment_id": deadline })),
            (&guest, json!({ "team_id": team })),
            (&guest, json!({ "appointment_id": appointment })),
            (&member, json!({ "team_id": Uuid::new_v4() })),
            (&member, json!({ "appointment_id": Uuid::new_v4() })),
            (&member, json!({ "team_id": deleted_team })),
            (&member, json!({ "appointment_id": deleted_appointment })),
        ] {
            assert_eq!(
                call(&frame, caller, name, params.clone()).await,
                Err(not_found()),
                "{name} {params}"
            );
        }
    }
    for caller in [&outsider, &guest] {
        assert_eq!(
            call(
                &frame,
                caller,
                "invite_link.revoke",
                json!({ "link_id": existing["id"] })
            )
            .await,
            Err(not_found())
        );
    }
    assert_eq!(
        call(
            &frame,
            &member,
            "invite_link.revoke",
            json!({ "link_id": Uuid::new_v4() })
        )
        .await,
        Err(not_found())
    );
    assert_eq!(count_links(&pool, false).await, 1);
    assert_eq!(count_links(&pool, true).await, 0);
}

#[sqlx::test]
async fn appointment_links_need_a_live_meeting(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Chor", None).await;
    insert_membership(&pool, &caller, team).await;
    let deadline = insert_appointment(&pool, team, "deadline").await;
    let cancelled = insert_appointment(&pool, team, "meeting").await;
    sqlx::query("UPDATE appointment SET status = 'cancelled' WHERE id = $1")
        .bind(cancelled)
        .execute(&pool)
        .await
        .unwrap();

    for (appointment, reason) in [(deadline, "no_response"), (cancelled, "cancelled")] {
        assert_eq!(
            create(&frame, &caller, json!({ "appointment_id": appointment })).await,
            Err(json!({
                "code": "validation_error",
                "params": { "field": "appointment", "reason": reason }
            }))
        );
    }
    assert_eq!(count_links(&pool, false).await, 0);
    assert_eq!(count_history(&pool).await, 0);
}

#[sqlx::test]
async fn lists_newest_first_with_state_creator_and_no_token(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let colleague = frame.test_actor(ActorKind::Person).await.unwrap();
    sqlx::query("UPDATE person SET display_name = 'Mira' WHERE id = $1")
        .bind(caller.id().uuid())
        .execute(&pool)
        .await
        .unwrap();
    let team = insert_team(&pool, "Chor", None).await;
    insert_membership(&pool, &caller, team).await;
    insert_membership(&pool, &colleague, team).await;
    let first = create(&frame, &caller, json!({ "team_id": team }))
        .await
        .unwrap();
    let second = create(&frame, &colleague, json!({ "team_id": team }))
        .await
        .unwrap();
    let third = create(&frame, &caller, json!({ "team_id": team }))
        .await
        .unwrap();
    sqlx::query("UPDATE invite_link SET expires_at = now() - interval '1 second' WHERE id = $1")
        .bind(second["id"].as_str().unwrap().parse::<Uuid>().unwrap())
        .execute(&pool)
        .await
        .unwrap();
    call(
        &frame,
        &colleague,
        "invite_link.revoke",
        json!({ "link_id": third["id"] }),
    )
    .await
    .unwrap();

    let listed = call(
        &frame,
        &colleague,
        "invite_link.list",
        json!({ "team_id": team }),
    )
    .await
    .unwrap();

    let links = listed["links"].as_array().unwrap();
    let summary: Vec<(&Value, &Value, &Value, &Value)> = links
        .iter()
        .map(|link| {
            (
                &link["id"],
                &link["kind"],
                &link["created_by"],
                &link["state"],
            )
        })
        .collect();
    assert_eq!(
        summary,
        [
            (
                &third["id"],
                &json!("team"),
                &json!("Mira"),
                &json!("revoked")
            ),
            (
                &second["id"],
                &json!("team"),
                &json!(null),
                &json!("expired")
            ),
            (
                &first["id"],
                &json!("team"),
                &json!("Mira"),
                &json!("active")
            ),
        ]
    );
    for link in links {
        let mut keys: Vec<&String> = link.as_object().unwrap().keys().collect();
        keys.sort();
        assert_eq!(
            keys,
            [
                "created_at",
                "created_by",
                "expires_at",
                "id",
                "kind",
                "state"
            ]
        );
    }
}

#[sqlx::test]
async fn lists_only_the_links_of_the_requested_target_and_at_most_100(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Chor", None).await;
    insert_membership(&pool, &caller, team).await;
    let appointment = insert_appointment(&pool, team, "meeting").await;
    create(&frame, &caller, json!({ "team_id": team }))
        .await
        .unwrap();
    let guest_link = create(&frame, &caller, json!({ "appointment_id": appointment }))
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO invite_link (kind, appointment_id, token_hash, created_by, created_at) \
         SELECT 'appointment', $1, sha256(g::text::bytea), $2, now() - g * interval '1 second' \
         FROM generate_series(1, 120) g",
    )
    .bind(appointment)
    .bind(caller.id().uuid())
    .execute(&pool)
    .await
    .unwrap();

    let team_links = call(
        &frame,
        &caller,
        "invite_link.list",
        json!({ "team_id": team }),
    )
    .await
    .unwrap();
    let appointment_links = call(
        &frame,
        &caller,
        "invite_link.list",
        json!({ "appointment_id": appointment }),
    )
    .await
    .unwrap();

    assert_eq!(team_links["links"].as_array().unwrap().len(), 1);
    let links = appointment_links["links"].as_array().unwrap();
    assert_eq!(links.len(), 100);
    assert_eq!(links[0]["id"], guest_link["id"]);
    assert_eq!(links[0]["kind"], "appointment");
    // Ein Termin-Link zeigt Terminende + 30 Tage.
    assert_eq!(links[0]["expires_at"], guest_link["expires_at"]);
}

#[sqlx::test]
async fn revoking_stops_the_link_and_is_idempotent_without_a_second_history_entry(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let colleague = frame.test_actor(ActorKind::Person).await.unwrap();
    let parent = insert_team(&pool, "Verein", None).await;
    let child = insert_team(&pool, "Jugend", Some(parent)).await;
    insert_membership(&pool, &caller, parent).await;
    insert_membership(&pool, &colleague, parent).await;
    insert_membership(&pool, &colleague, child).await;
    let created = create(&frame, &caller, json!({ "team_id": parent }))
        .await
        .unwrap();
    let token = created["token"].as_str().unwrap();
    let id = created["id"].as_str().unwrap();
    assert!(is_valid_token(&pool, token).await);

    for _ in 0..2 {
        let result = call(
            &frame,
            &colleague,
            "invite_link.revoke",
            json!({ "link_id": id }),
        )
        .await
        .unwrap();
        assert_eq!(result, json!({ "id": id }));
    }

    assert!(!is_valid_token(&pool, token).await);
    let history: Vec<(String, Uuid, Uuid)> = sqlx::query_as(
        "SELECT action, actor, object_id FROM history WHERE action = 'invite_link.revoke'",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        history,
        [(
            "invite_link.revoke".to_owned(),
            colleague.id().uuid(),
            id.parse::<Uuid>().unwrap(),
        )]
    );
    let events: Vec<Value> =
        sqlx::query_scalar("SELECT payload FROM outbox WHERE event = 'invite_link.revoked'")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(
        events,
        [json!({ "id": id, "target": { "team_id": parent } })]
    );
    let listed = call(
        &frame,
        &caller,
        "invite_link.list",
        json!({ "team_id": parent }),
    )
    .await
    .unwrap();
    assert_eq!(listed["links"][0]["state"], "revoked");
}

#[sqlx::test]
async fn revoking_an_appointment_link_works_for_a_member_and_the_link_stops(pool: PgPool) {
    let (frame, caller) = frame_and_caller(&pool).await;
    let team = insert_team(&pool, "Chor", None).await;
    insert_membership(&pool, &caller, team).await;
    let appointment = insert_appointment(&pool, team, "meeting").await;
    let created = create(&frame, &caller, json!({ "appointment_id": appointment }))
        .await
        .unwrap();

    call(
        &frame,
        &caller,
        "invite_link.revoke",
        json!({ "link_id": created["id"] }),
    )
    .await
    .unwrap();

    assert!(!is_valid_token(&pool, created["token"].as_str().unwrap()).await);
}

#[test]
fn operation_schema_snapshot() {
    let operations = Frame::describe();
    let found: Vec<&Value> = [
        "invite_link.create",
        "invite_link.list",
        "invite_link.revoke",
    ]
    .iter()
    .map(|name| {
        operations
            .as_array()
            .unwrap()
            .iter()
            .find(|operation| operation["name"] == *name)
            .unwrap()
    })
    .collect();
    insta::assert_json_snapshot!(found);
}

fn app(pool: &PgPool) -> Router {
    chronos_web::router(
        std::path::Path::new("/nonexistent-frontend"),
        Frame::new(pool.clone(), Environment::Test),
        None,
        chronos_core::guest::GuestStore::new(pool.clone()),
        chronos_web::Instance::default(),
    )
}

async fn http(app: &Router, name: &str, params: Value) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(Method::POST)
        .uri(format!("/api/v1/operations/{name}"))
        .header("content-type", "application/json")
        .body(Body::from(params.to_string()))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, serde_json::from_slice(&body).unwrap())
}

#[sqlx::test]
async fn create_list_and_revoke_are_reachable_over_http(pool: PgPool) {
    let app = app(&pool);
    let (_, team) = http(&app, "team.create", json!({ "name": "Jugendchor" })).await;

    let (status, created) =
        http(&app, "invite_link.create", json!({ "team_id": team["id"] })).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(created["path"], "/beitreten");

    let (status, listed) = http(&app, "invite_link.list", json!({ "team_id": team["id"] })).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(listed["links"][0]["state"], "active");

    let (status, revoked) = http(
        &app,
        "invite_link.revoke",
        json!({ "link_id": created["id"] }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(revoked, json!({ "id": created["id"] }));

    let (status, error) = http(
        &app,
        "invite_link.list",
        json!({ "team_id": Uuid::new_v4() }),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(error["code"], "not_found");
    let (status, error) = http(&app, "invite_link.create", json!({})).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(error["code"], "invalid_params");
}
