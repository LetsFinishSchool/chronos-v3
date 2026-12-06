//! Team-Operationen über HTTP (#96): `POST /api/v1/operations/{name}` gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use chronos_core::{Environment, Frame};
use chronos_domain as _;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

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
