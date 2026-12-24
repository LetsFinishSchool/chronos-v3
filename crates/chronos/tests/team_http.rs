//! Team-Operationen über HTTP (#96): `POST /api/v1/operations/{name}` gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{HeaderMap, Method, Request, StatusCode};
use chronos_core::{ActorKind, Environment, Frame, Run};
// Bindet `chronos-domain` ein, damit die Team-Operationen im Verzeichnis der Operationen stehen.
use chronos_domain as _;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

/// Die Anfragen berühren keine Dateien der Oberfläche.
const NO_FRONTEND: &str = "/nonexistent-frontend";

fn app(pool: &PgPool, environment: Environment) -> Router {
    chronos_web::router(
        std::path::Path::new(NO_FRONTEND),
        Frame::new(pool.clone(), environment),
        None,
        chronos_core::guest::GuestStore::new(pool.clone()),
        chronos_web::Instance::default(),
    )
}

struct Reply {
    status: StatusCode,
    headers: HeaderMap,
    body: Value,
}

impl Reply {
    fn correlation_id(&self) -> Uuid {
        Uuid::parse_str(self.headers["x-correlation-id"].to_str().unwrap()).unwrap()
    }
}

async fn call(app: &Router, name: &str, params: Value) -> Reply {
    call_with(app, name, params, &[]).await
}

async fn call_with(app: &Router, name: &str, params: Value, headers: &[(&str, &str)]) -> Reply {
    send(app, name, &params.to_string(), headers).await
}

async fn call_raw(app: &Router, name: &str, body: &str) -> Reply {
    send(app, name, body, &[]).await
}

async fn send(app: &Router, name: &str, body: &str, headers: &[(&str, &str)]) -> Reply {
    let mut request = Request::builder()
        .method(Method::POST)
        .uri(format!("/api/v1/operations/{name}"))
        .header("content-type", "application/json");
    for (key, value) in headers {
        request = request.header(*key, *value);
    }
    let request = request.body(Body::from(body.to_owned())).unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let (parts, body) = response.into_parts();
    let body = to_bytes(body, usize::MAX).await.unwrap();
    Reply {
        status: parts.status,
        headers: parts.headers,
        body: serde_json::from_slice(&body).unwrap(),
    }
}

#[sqlx::test]
async fn create_list_and_rename_a_team_over_http(pool: PgPool) {
    let app = app(&pool, Environment::Test);

    let created = call(&app, "team.create", json!({ "name": "  Jugendchor " })).await;
    assert_eq!(created.status, StatusCode::OK);
    assert_eq!(created.body["name"], "Jugendchor");
    let id = created.body["id"].clone();

    let listed = call(&app, "team.list", json!({})).await;
    assert_eq!(listed.status, StatusCode::OK);
    assert_eq!(
        listed.body,
        json!({ "teams": [{
            "id": id, "name": "Jugendchor", "parent_team_id": null, "member": true
        }] })
    );

    let renamed = call(
        &app,
        "team.rename",
        json!({ "team_id": id, "name": "Kinderchor" }),
    )
    .await;
    assert_eq!(renamed.status, StatusCode::OK);
    assert_eq!(renamed.body, json!({ "id": id, "name": "Kinderchor" }));

    let listed = call(&app, "team.list", json!({})).await;
    assert_eq!(
        listed.body,
        json!({ "teams": [{
            "id": id, "name": "Kinderchor", "parent_team_id": null, "member": true
        }] })
    );
}

#[sqlx::test]
async fn empty_name_is_422_with_validation_error(pool: PgPool) {
    let app = app(&pool, Environment::Test);

    let reply = call(&app, "team.create", json!({ "name": "   " })).await;

    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(reply.body["code"], "validation_error");
    assert_eq!(
        reply.body["params"],
        json!({ "field": "name", "reason": "empty" })
    );
}

#[sqlx::test]
async fn team_of_someone_else_is_404_not_found(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let stranger = frame.test_actor(ActorKind::Person).await.unwrap();
    let foreign = frame
        .execute(
            &stranger,
            "team.create",
            json!({ "name": "Fremd" }),
            Uuid::new_v4(),
            Run::Apply,
        )
        .await
        .unwrap()
        .result;
    let app = app(&pool, Environment::Test);

    let reply = call(
        &app,
        "team.rename",
        json!({ "team_id": foreign["id"], "name": "Meins" }),
    )
    .await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    assert_eq!(reply.body["code"], "not_found");
    let name: String = sqlx::query_scalar("SELECT name FROM team")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(name, "Fremd");
}

#[sqlx::test]
async fn without_test_mode_and_session_the_request_is_401(pool: PgPool) {
    let app = app(&pool, Environment::Production);

    let reply = call(&app, "team.create", json!({ "name": "Chor" })).await;

    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
    assert_eq!(reply.body["code"], "unauthenticated");
    for table in ["person", "team", "history", "outbox"] {
        assert_eq!(count(&pool, table).await, 0, "table {table}");
    }
}

async fn count(pool: &PgPool, table: &str) -> i64 {
    let sql = match table {
        "person" => "SELECT count(*) FROM person WHERE kind <> 'rule'",
        "team" => "SELECT count(*) FROM team",
        "history" => "SELECT count(*) FROM history",
        "outbox" => "SELECT count(*) FROM outbox",
        other => panic!("unknown table {other}"),
    };
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

#[sqlx::test]
async fn correlation_id_comes_from_the_server_and_reaches_history_and_event(pool: PgPool) {
    let app = app(&pool, Environment::Test);
    let sent = Uuid::new_v4();

    let reply = call_with(
        &app,
        "team.create",
        json!({ "name": "Chor" }),
        &[("x-correlation-id", &sent.to_string())],
    )
    .await;

    assert_eq!(reply.status, StatusCode::OK);
    let correlation_id = reply.correlation_id();
    assert_ne!(correlation_id, sent, "the header of the client is ignored");
    let history: Vec<Uuid> = sqlx::query_scalar("SELECT correlation_id FROM history")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(history, vec![correlation_id]);
    let outbox: Vec<Uuid> = sqlx::query_scalar("SELECT correlation_id FROM outbox")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(outbox, vec![correlation_id]);
}

#[sqlx::test]
async fn every_request_gets_its_own_correlation_id_also_in_the_error_body(pool: PgPool) {
    let app = app(&pool, Environment::Test);

    let first = call(&app, "team.create", json!({ "name": "" })).await;
    let second = call(&app, "team.create", json!({ "name": "" })).await;

    assert_eq!(first.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        first.body["correlation_id"],
        first.correlation_id().to_string()
    );
    assert_ne!(first.correlation_id(), second.correlation_id());
}

#[sqlx::test]
async fn unknown_operation_is_404_even_with_an_unreadable_body(pool: PgPool) {
    let app = app(&pool, Environment::Test);

    for body in ["", "kein json"] {
        let reply = call_raw(&app, "gibt.es.nicht", body).await;
        assert_eq!(reply.status, StatusCode::NOT_FOUND, "body {body:?}");
        assert_eq!(reply.body["code"], "unknown_operation");
    }
}

#[sqlx::test]
async fn unreadable_body_or_wrong_parameter_type_is_422_invalid_params(pool: PgPool) {
    let app = app(&pool, Environment::Test);

    for body in ["", "kein json", r#"{ "name": 1 }"#] {
        let reply = call_raw(&app, "team.create", body).await;
        assert_eq!(
            reply.status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "body {body:?}"
        );
        assert_eq!(reply.body["code"], "invalid_params");
    }
}

#[sqlx::test]
async fn undecodable_operation_name_is_404_unknown_operation(pool: PgPool) {
    let app = app(&pool, Environment::Test);

    let reply = call_raw(&app, "%FF", "{}").await;

    assert_eq!(reply.status, StatusCode::NOT_FOUND);
    assert_eq!(reply.body["code"], "unknown_operation");
    assert_eq!(
        reply.body["correlation_id"],
        reply.correlation_id().to_string()
    );
}

#[sqlx::test]
async fn unknown_path_under_api_is_404_unknown_route(pool: PgPool) {
    let app = app(&pool, Environment::Test);
    let request = Request::builder()
        .uri("/api/v1/nichts")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let header = response.headers()["x-correlation-id"]
        .to_str()
        .unwrap()
        .to_owned();
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let body: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(body["code"], "unknown_route");
    assert_eq!(body["correlation_id"], header);
}
