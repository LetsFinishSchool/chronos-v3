//! Team-Operationen über HTTP (#96): `POST /api/v1/operations/{name}` gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use chronos_core::{ActorKind, Environment, Frame, Run};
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
    )
}

struct Reply {
    status: StatusCode,
    body: Value,
}

async fn call(app: &Router, name: &str, params: Value) -> Reply {
    let request = Request::builder()
        .method(Method::POST)
        .uri(format!("/api/v1/operations/{name}"))
        .header("content-type", "application/json")
        .body(Body::from(params.to_string()))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let (parts, body) = response.into_parts();
    let body = to_bytes(body, usize::MAX).await.unwrap();
    Reply {
        status: parts.status,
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
        json!({ "teams": [{ "id": id, "name": "Jugendchor" }] })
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
        json!({ "teams": [{ "id": id, "name": "Kinderchor" }] })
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
        "person" => "SELECT count(*) FROM person",
        "team" => "SELECT count(*) FROM team",
        "history" => "SELECT count(*) FROM history",
        "outbox" => "SELECT count(*) FROM outbox",
        other => panic!("unknown table {other}"),
    };
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}
