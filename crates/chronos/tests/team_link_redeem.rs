//! Operationen `team_link.preview` und `team_link.redeem` (#453) gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use std::time::Duration;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use chronos_core::{ActorKind, Environment, Frame, Principal, Run};
use chronos_domain as _;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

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

fn guests_only() -> Value {
    json!({
        "code": "validation_error",
        "params": { "field": "token", "reason": "guests_only" },
    })
}

struct Setup {
    pool: PgPool,
    frame: Frame,
    /// Mitglied des Teams, erzeugt die Links.
    owner: Principal,
    /// Will beitreten.
    joiner: Principal,
}

async fn setup(pool: PgPool) -> Setup {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let owner = frame.test_actor(ActorKind::Person).await.unwrap();
    let joiner = frame.test_actor(ActorKind::Person).await.unwrap();
    Setup {
        pool,
        frame,
        owner,
        joiner,
    }
}

impl Setup {
    async fn team_link(&self, team: Uuid) -> Value {
        call(
            &self.frame,
            &self.owner,
            "invite_link.create",
            json!({ "team_id": team }),
        )
        .await
        .unwrap()
    }

    async fn redeem(&self, caller: &Principal, token: &str) -> Result<Value, Value> {
        call(
            &self.frame,
            caller,
            "team_link.redeem",
            json!({ "token": token }),
        )
        .await
    }

    async fn preview(&self, token: &str) -> Result<Value, Value> {
        call(
            &self.frame,
            &self.joiner,
            "team_link.preview",
            json!({ "token": token }),
        )
        .await
    }

    async fn is_direct_member(&self, person: &Principal, team: Uuid) -> bool {
        sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM membership WHERE person_id = $1 AND team_id = $2)",
        )
        .bind(person.id().uuid())
        .bind(team)
        .fetch_one(&self.pool)
        .await
        .unwrap()
    }

    async fn count(&self, sql: &'static str) -> i64 {
        sqlx::query_scalar(sql).fetch_one(&self.pool).await.unwrap()
    }
}

#[sqlx::test]
async fn joining_a_root_team_makes_the_person_a_member_with_history_and_event(pool: PgPool) {
    let s = setup(pool).await;
    let team = insert_team(&s.pool, "Jugendchor", None).await;
    insert_membership(&s.pool, &s.owner, team).await;
    let link = s.team_link(team).await;

    let result = s
        .redeem(&s.joiner, link["token"].as_str().unwrap())
        .await
        .unwrap();

    assert_eq!(result, json!({ "team_id": team, "joined": true }));
    assert!(s.is_direct_member(&s.joiner, team).await);
    let (action, object_kind, object_id): (String, String, Uuid) = sqlx::query_as(
        "SELECT action, object_kind, object_id FROM history WHERE action = 'team.member_add'",
    )
    .fetch_one(&s.pool)
    .await
    .unwrap();
    assert_eq!(
        (action.as_str(), object_kind.as_str(), object_id),
        ("team.member_add", "team", team)
    );
    let payload: Value =
        sqlx::query_scalar("SELECT payload FROM outbox WHERE event = 'team.member_added'")
            .fetch_one(&s.pool)
            .await
            .unwrap();
    assert_eq!(
        payload,
        json!({
            "team_id": team,
            "person_id": s.joiner.id(),
            "via": "link",
            "link_id": link["id"],
        })
    );
}

#[sqlx::test]
async fn joining_again_changes_nothing_and_writes_no_history_or_event(pool: PgPool) {
    let s = setup(pool).await;
    let team = insert_team(&s.pool, "Jugendchor", None).await;
    insert_membership(&s.pool, &s.owner, team).await;
    let token = s.team_link(team).await["token"]
        .as_str()
        .unwrap()
        .to_owned();
    s.redeem(&s.joiner, &token).await.unwrap();

    let again = s.redeem(&s.joiner, &token).await.unwrap();
    let by_owner = s.redeem(&s.owner, &token).await.unwrap();

    assert_eq!(again, json!({ "team_id": team, "joined": false }));
    assert_eq!(by_owner, json!({ "team_id": team, "joined": false }));
    assert_eq!(
        s.count("SELECT count(*) FROM history WHERE action = 'team.member_add'")
            .await,
        1
    );
    assert_eq!(
        s.count("SELECT count(*) FROM outbox WHERE event = 'team.member_added'")
            .await,
        1
    );
    assert_eq!(
        s.count("SELECT count(*) FROM membership WHERE team_id = (SELECT id FROM team)")
            .await,
        2
    );
}

#[sqlx::test]
async fn a_member_of_a_sub_team_only_joins_the_root_team_like_anybody_else(pool: PgPool) {
    let s = setup(pool).await;
    let root = insert_team(&s.pool, "Verein", None).await;
    let child = insert_team(&s.pool, "Chor", Some(root)).await;
    insert_membership(&s.pool, &s.owner, root).await;
    insert_membership(&s.pool, &s.joiner, child).await;
    let token = s.team_link(root).await["token"]
        .as_str()
        .unwrap()
        .to_owned();

    let result = s.redeem(&s.joiner, &token).await.unwrap();

    // Seit #481 erbt die Mitgliedschaft nicht: Die Zeile im Unter-Team macht niemanden zum
    // Mitglied des Wurzel-Teams.
    assert_eq!(result, json!({ "team_id": root, "joined": true }));
    assert!(s.is_direct_member(&s.joiner, root).await);
    assert!(s.is_direct_member(&s.joiner, child).await);
    assert_eq!(
        s.count("SELECT count(*) FROM history WHERE action = 'team.member_add'")
            .await,
        1
    );
}

#[sqlx::test]
async fn a_sub_team_link_is_refused_with_guests_only_and_adds_nobody(pool: PgPool) {
    let s = setup(pool).await;
    let root = insert_team(&s.pool, "Verein", None).await;
    let child = insert_team(&s.pool, "Chor", Some(root)).await;
    insert_membership(&s.pool, &s.owner, child).await;
    let link = s.team_link(child).await;
    assert_eq!(link["guests_only"], true);
    let token = link["token"].as_str().unwrap();

    let error = s.redeem(&s.joiner, token).await.unwrap_err();
    let by_member = s.redeem(&s.owner, token).await.unwrap_err();

    assert_eq!(error, guests_only());
    assert_eq!(by_member, guests_only());
    assert!(!s.is_direct_member(&s.joiner, child).await);
    assert_eq!(
        s.count("SELECT count(*) FROM history WHERE action = 'team.member_add'")
            .await,
        0
    );
}

#[sqlx::test]
async fn invalid_links_are_all_not_found_for_preview_and_redeem(pool: PgPool) {
    let s = setup(pool).await;
    let team = insert_team(&s.pool, "Jugendchor", None).await;
    insert_membership(&s.pool, &s.owner, team).await;

    let revoked = s.team_link(team).await;
    call(
        &s.frame,
        &s.owner,
        "invite_link.revoke",
        json!({ "link_id": revoked["id"] }),
    )
    .await
    .unwrap();

    let expired = s.team_link(team).await;
    sqlx::query("UPDATE invite_link SET expires_at = now() - interval '1 second' WHERE id = $1")
        .bind(expired["id"].as_str().unwrap().parse::<Uuid>().unwrap())
        .execute(&s.pool)
        .await
        .unwrap();

    let appointment: Uuid = sqlx::query_scalar(
        "INSERT INTO appointment (team_id, kind, title, starts_at, ends_at, time_zone) \
         VALUES ($1, 'meeting', 'Probe', now() + interval '1 day', now() + interval '2 days', \
                 'Europe/Berlin') RETURNING id",
    )
    .bind(team)
    .fetch_one(&s.pool)
    .await
    .unwrap();
    let appointment_link = call(
        &s.frame,
        &s.owner,
        "invite_link.create",
        json!({ "appointment_id": appointment }),
    )
    .await
    .unwrap();

    let deleted_team = insert_team(&s.pool, "Weg", None).await;
    insert_membership(&s.pool, &s.owner, deleted_team).await;
    let deleted_link = s.team_link(deleted_team).await;
    call(
        &s.frame,
        &s.owner,
        "team.delete",
        json!({ "team_id": deleted_team }),
    )
    .await
    .unwrap();

    let unknown = chronos_core::invite_token::InviteToken::generate().unwrap();
    let tokens = [
        revoked["token"].as_str().unwrap(),
        expired["token"].as_str().unwrap(),
        appointment_link["token"].as_str().unwrap(),
        deleted_link["token"].as_str().unwrap(),
        unknown.as_str(),
        "",
        "kein-token",
    ];
    for token in tokens {
        assert_eq!(s.preview(token).await.unwrap_err(), not_found(), "{token}");
        assert_eq!(
            s.redeem(&s.joiner, token).await.unwrap_err(),
            not_found(),
            "{token}"
        );
    }
    assert_eq!(
        s.count("SELECT count(*) FROM history WHERE action = 'team.member_add'")
            .await,
        0
    );
}

#[sqlx::test]
async fn a_guest_calling_redeem_gets_not_found_and_joins_nothing(pool: PgPool) {
    let s = setup(pool).await;
    let team = insert_team(&s.pool, "Jugendchor", None).await;
    insert_membership(&s.pool, &s.owner, team).await;
    let token = s.team_link(team).await["token"]
        .as_str()
        .unwrap()
        .to_owned();
    let guest = s.frame.test_actor(ActorKind::Guest).await.unwrap();

    let error = s.redeem(&guest, &token).await.unwrap_err();

    assert_eq!(error, not_found());
    assert!(!s.is_direct_member(&guest, team).await);
}

#[sqlx::test]
async fn preview_shows_name_and_guests_only_and_writes_nothing(pool: PgPool) {
    let s = setup(pool).await;
    let root = insert_team(&s.pool, "Verein", None).await;
    let child = insert_team(&s.pool, "Chor", Some(root)).await;
    insert_membership(&s.pool, &s.owner, root).await;
    insert_membership(&s.pool, &s.owner, child).await;
    let root_link = s.team_link(root).await;
    let child_link = s.team_link(child).await;
    let history_before = s.count("SELECT count(*) FROM history WHERE true").await;

    let root_preview = s.preview(root_link["token"].as_str().unwrap()).await;
    let child_preview = s.preview(child_link["token"].as_str().unwrap()).await;

    assert_eq!(
        root_preview.unwrap(),
        json!({ "team_name": "Verein", "guests_only": false })
    );
    assert_eq!(
        child_preview.unwrap(),
        json!({ "team_name": "Chor", "guests_only": true })
    );
    assert_eq!(
        s.count("SELECT count(*) FROM history WHERE true").await,
        history_before
    );
    assert_eq!(s.count("SELECT count(*) FROM membership").await, 2);
}

#[sqlx::test]
async fn a_dry_run_joins_nobody(pool: PgPool) {
    let s = setup(pool).await;
    let team = insert_team(&s.pool, "Jugendchor", None).await;
    insert_membership(&s.pool, &s.owner, team).await;
    let token = s.team_link(team).await["token"]
        .as_str()
        .unwrap()
        .to_owned();

    s.frame
        .execute(
            &s.joiner,
            "team_link.redeem",
            json!({ "token": token }),
            Uuid::new_v4(),
            Run::DryRun,
        )
        .await
        .unwrap();

    assert!(!s.is_direct_member(&s.joiner, team).await);
}

#[sqlx::test]
async fn redeeming_while_the_team_is_being_deleted_never_leaves_a_member_of_a_live_team(
    pool: PgPool,
) {
    let s = setup(pool).await;
    let team = insert_team(&s.pool, "Jugendchor", None).await;
    insert_membership(&s.pool, &s.owner, team).await;
    let token = s.team_link(team).await["token"]
        .as_str()
        .unwrap()
        .to_owned();

    // `team_link.redeem` hält die geteilte Sperre auf dem Team und wartet danach beim Einfügen
    // der Mitgliedschaft auf diese Zeile (Fremdschlüssel auf `person`).
    let mut holding = s.pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM person WHERE id = $1 FOR UPDATE")
        .bind(s.joiner.id().uuid())
        .fetch_one(&mut *holding)
        .await
        .unwrap();
    let redeeming = tokio::spawn({
        let (frame, joiner) = (s.frame.clone(), s.joiner);
        async move {
            call(
                &frame,
                &joiner,
                "team_link.redeem",
                json!({ "token": token }),
            )
            .await
        }
    });
    wait_until_statements_wait_for_a_lock(&s.pool, 1).await;

    let deleting = tokio::spawn({
        let (frame, owner) = (s.frame.clone(), s.owner);
        async move { call(&frame, &owner, "team.delete", json!({ "team_id": team })).await }
    });
    wait_until_statements_wait_for_a_lock(&s.pool, 2).await;
    holding.commit().await.unwrap();
    let redeemed = redeeming.await.unwrap();
    let deleted = deleting.await.unwrap();

    // Der Beitritt war zuerst an der Sperre; danach ist das Team gelöscht.
    assert_eq!(
        redeemed.unwrap(),
        json!({ "team_id": team, "joined": true })
    );
    deleted.unwrap();
    assert_eq!(
        s.count("SELECT count(*) FROM team WHERE deleted_at IS NULL")
            .await,
        0
    );
}

#[sqlx::test]
async fn two_simultaneous_redemptions_by_one_person_write_history_and_event_once(pool: PgPool) {
    let s = setup(pool).await;
    let team = insert_team(&s.pool, "Jugendchor", None).await;
    insert_membership(&s.pool, &s.owner, team).await;
    let token = s.team_link(team).await["token"]
        .as_str()
        .unwrap()
        .to_owned();

    let redeem = || {
        let (frame, joiner, token) = (s.frame.clone(), s.joiner, token.clone());
        tokio::spawn(async move {
            call(
                &frame,
                &joiner,
                "team_link.redeem",
                json!({ "token": token }),
            )
            .await
        })
    };
    let (first, second) = (redeem(), redeem());
    let results = [
        first.await.unwrap().unwrap(),
        second.await.unwrap().unwrap(),
    ];

    let joined = results.iter().filter(|r| r["joined"] == true).count();
    assert_eq!(joined, 1, "{results:?}");
    assert_eq!(
        s.count("SELECT count(*) FROM history WHERE action = 'team.member_add'")
            .await,
        1
    );
    assert_eq!(
        s.count("SELECT count(*) FROM outbox WHERE event = 'team.member_added'")
            .await,
        1
    );
}

#[sqlx::test]
async fn redeeming_after_the_team_is_deleted_is_not_found(pool: PgPool) {
    let s = setup(pool).await;
    let team = insert_team(&s.pool, "Jugendchor", None).await;
    insert_membership(&s.pool, &s.owner, team).await;
    let token = s.team_link(team).await["token"]
        .as_str()
        .unwrap()
        .to_owned();
    call(
        &s.frame,
        &s.owner,
        "team.delete",
        json!({ "team_id": team }),
    )
    .await
    .unwrap();

    assert_eq!(s.redeem(&s.joiner, &token).await.unwrap_err(), not_found());
    assert!(!s.is_direct_member(&s.joiner, team).await);
}

async fn wait_until_statements_wait_for_a_lock(pool: &PgPool, expected: i64) {
    for _ in 0..100 {
        let waiting: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM pg_stat_activity \
             WHERE datname = current_database() AND wait_event_type = 'Lock'",
        )
        .fetch_one(pool)
        .await
        .unwrap();
        if waiting >= expected {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("fewer than {expected} statements waited for a lock within five seconds");
}

#[test]
fn operation_schema_snapshot() {
    let operations = Frame::describe();
    let found: Vec<&Value> = ["team_link.preview", "team_link.redeem"]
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
async fn preview_and_redeem_are_reachable_over_http(pool: PgPool) {
    let app = app(&pool);
    let (_, team) = http(&app, "team.create", json!({ "name": "Jugendchor" })).await;
    let (_, link) = http(&app, "invite_link.create", json!({ "team_id": team["id"] })).await;
    let token = link["token"].clone();

    let (status, preview) = http(&app, "team_link.preview", json!({ "token": token })).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        preview,
        json!({ "team_name": "Jugendchor", "guests_only": false })
    );

    let (status, redeemed) = http(&app, "team_link.redeem", json!({ "token": token })).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(redeemed, json!({ "team_id": team["id"], "joined": false }));

    let (status, error) = http(&app, "team_link.preview", json!({ "token": "unbekannt" })).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(error["code"], "not_found");
}
