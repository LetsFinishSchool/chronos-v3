//! Operation `guest.claim` (#463) gegen echtes PostgreSQL, mit Gästen aus dem `GuestStore`.
//! Voraussetzung: `DATABASE_URL` und `DATABASE_URL_APP`.

use chronos_core::guest::{GuestStore, GuestToken};
use chronos_core::invite_links::find_valid;
use chronos_core::invite_token::InviteToken;
use chronos_core::{ActorKind, Environment, Frame, Principal, Run};
use chronos_domain::appointments::{AppointmentId, has_appointment_access};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

async fn call(
    frame: &Frame,
    caller: &Principal,
    operation: &str,
    params: Value,
) -> Result<Value, Value> {
    frame
        .execute(caller, operation, params, Uuid::new_v4(), Run::Apply)
        .await
        .map(|outcome| outcome.result)
        .map_err(|error| serde_json::to_value(error).unwrap())
}

fn not_found() -> Value {
    json!({ "code": "not_found", "params": {} })
}

struct World {
    pool: PgPool,
    frame: Frame,
    store: GuestStore,
    /// Mitglied des Wurzel-Teams, erzeugt die Links.
    owner: Principal,
    /// Das Konto, das übernimmt.
    account: Principal,
    team: Uuid,
    sub_team: Uuid,
    appointment: Uuid,
}

/// Ein Gast samt Rückkehr-Token und seinem Link.
struct Guest {
    person: Uuid,
    return_token: String,
    link: Uuid,
}

async fn insert_team(pool: &PgPool, name: &str, parent: Option<Uuid>) -> Uuid {
    sqlx::query_scalar("INSERT INTO team (name, parent_team_id) VALUES ($1, $2) RETURNING id")
        .bind(name)
        .bind(parent)
        .fetch_one(pool)
        .await
        .unwrap()
}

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

impl World {
    async fn new(pool: PgPool) -> Self {
        let frame = Frame::new(pool.clone(), Environment::Test);
        let owner = frame.test_actor(ActorKind::Person).await.unwrap();
        let account = frame.test_actor(ActorKind::Person).await.unwrap();
        let team = insert_team(&pool, "Chor", None).await;
        let sub_team = insert_team(&pool, "Tenor", Some(team)).await;
        for member_team in [team, sub_team] {
            sqlx::query("INSERT INTO membership (person_id, team_id) VALUES ($1, $2)")
                .bind(owner.id().uuid())
                .bind(member_team)
                .execute(&pool)
                .await
                .unwrap();
        }
        let appointment = insert_appointment(&pool, team, "1 day", "2 days").await;
        Self {
            store: GuestStore::new(pool.clone()),
            frame,
            pool,
            owner,
            account,
            team,
            sub_team,
            appointment,
        }
    }

    /// Ein neuer Link; `target` ist `{ "team_id": … }` oder `{ "appointment_id": … }`.
    async fn link(&self, target: Value) -> Value {
        call(&self.frame, &self.owner, "invite_link.create", target)
            .await
            .unwrap()
    }

    async fn guest_of(&self, link: &Value, name: &str) -> Guest {
        let token = InviteToken::from_fragment(link["token"].as_str().unwrap());
        let mut conn = self.pool.acquire().await.unwrap();
        let found = find_valid(&mut conn, &token).await.unwrap().unwrap();
        drop(conn);
        let (cookie, return_token) = self.store.join(&found, name).await.unwrap();
        let principal = self.store.resolve(&cookie).await.unwrap().unwrap();
        Guest {
            person: principal.id().uuid(),
            return_token: return_token.as_str().to_owned(),
            link: found.id.uuid(),
        }
    }

    async fn appointment_guest(&self, name: &str) -> Guest {
        let link = self
            .link(json!({ "appointment_id": self.appointment }))
            .await;
        self.guest_of(&link, name).await
    }

    async fn respond(&self, person: Uuid, appointment: Uuid, status: &str) {
        sqlx::query("INSERT INTO response (appointment_id, person_id, status) VALUES ($1, $2, $3)")
            .bind(appointment)
            .bind(person)
            .bind(status)
            .execute(&self.pool)
            .await
            .unwrap();
    }

    async fn claim(&self, params: Value) -> Result<Value, Value> {
        call(&self.frame, &self.account, "guest.claim", params).await
    }

    async fn status_of(&self, person: Uuid, appointment: Uuid) -> Option<String> {
        sqlx::query_scalar(
            "SELECT status FROM response WHERE person_id = $1 AND appointment_id = $2",
        )
        .bind(person)
        .bind(appointment)
        .fetch_optional(&self.pool)
        .await
        .unwrap()
    }

    async fn count(&self, sql: &'static str, person: Uuid) -> i64 {
        sqlx::query_scalar(sql)
            .bind(person)
            .fetch_one(&self.pool)
            .await
            .unwrap()
    }

    async fn has_access(&self, person: &Principal, appointment: Uuid) -> bool {
        let mut conn = self.pool.acquire().await.unwrap();
        has_appointment_access(&mut conn, person.id(), AppointmentId::new(appointment))
            .await
            .unwrap()
    }

    async fn is_member(&self, person: Uuid, team: Uuid) -> bool {
        sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM membership WHERE person_id = $1 AND team_id = $2)",
        )
        .bind(person)
        .bind(team)
        .fetch_one(&self.pool)
        .await
        .unwrap()
    }
}

#[sqlx::test]
async fn an_appointment_guest_hands_responses_and_access_to_the_account(pool: PgPool) {
    let w = World::new(pool).await;
    let guest = w.appointment_guest("Gast Anna").await;
    w.respond(guest.person, w.appointment, "accepted").await;
    sqlx::query("UPDATE person SET notify_email = 'anna@example.org' WHERE id = $1")
        .bind(guest.person)
        .execute(&w.pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO push_subscription (person, endpoint, p256dh, auth) \
         VALUES ($1, 'https://push.example/1', 'k', 'a')",
    )
    .bind(guest.person)
    .execute(&w.pool)
    .await
    .unwrap();

    let result = w
        .claim(json!({ "return_token": guest.return_token }))
        .await
        .unwrap();

    assert_eq!(
        result,
        json!({
            "team_id": null,
            "appointment_id": w.appointment,
            "responses_taken_over": 1,
            "responses_dropped": 0,
        })
    );
    let account = w.account.id().uuid();
    assert_eq!(
        w.status_of(account, w.appointment).await.as_deref(),
        Some("accepted")
    );
    assert_eq!(w.status_of(guest.person, w.appointment).await, None);
    assert!(w.has_access(&w.account, w.appointment).await);
    assert!(!w.is_member(account, w.team).await);

    assert_eq!(
        w.count(
            "SELECT count(*) FROM guest WHERE person_id = $1",
            guest.person
        )
        .await,
        0
    );
    let (name, email): (Option<String>, Option<String>) =
        sqlx::query_as("SELECT display_name, notify_email FROM person WHERE id = $1")
            .bind(guest.person)
            .fetch_one(&w.pool)
            .await
            .unwrap();
    assert_eq!((name, email), (None, None));
    assert_eq!(
        w.count(
            "SELECT count(*) FROM push_subscription WHERE person = $1",
            guest.person
        )
        .await,
        0
    );

    let (action, object_kind, object_id): (String, String, Uuid) = sqlx::query_as(
        "SELECT action, object_kind, object_id FROM history WHERE action = 'guest.claim'",
    )
    .fetch_one(&w.pool)
    .await
    .unwrap();
    assert_eq!(
        (action.as_str(), object_kind.as_str(), object_id),
        ("guest.claim", "invite_link", guest.link)
    );
    let payload: Value =
        sqlx::query_scalar("SELECT payload FROM outbox WHERE event = 'guest.claimed'")
            .fetch_one(&w.pool)
            .await
            .unwrap();
    assert_eq!(payload["person_id"], json!(w.account.id()));
}

#[sqlx::test]
async fn the_answer_of_the_account_wins_a_conflict_per_appointment(pool: PgPool) {
    let w = World::new(pool).await;
    let second = insert_appointment(&w.pool, w.team, "3 days", "4 days").await;
    let guest = w.appointment_guest("Gast").await;
    let account = w.account.id().uuid();
    w.respond(guest.person, w.appointment, "accepted").await;
    w.respond(guest.person, second, "accepted").await;
    w.respond(account, w.appointment, "declined").await;

    let result = w
        .claim(json!({ "return_token": guest.return_token }))
        .await
        .unwrap();

    assert_eq!(result["responses_taken_over"], 1);
    assert_eq!(result["responses_dropped"], 1);
    assert_eq!(
        w.status_of(account, w.appointment).await.as_deref(),
        Some("declined")
    );
    assert_eq!(
        w.status_of(account, second).await.as_deref(),
        Some("accepted")
    );
    assert_eq!(
        w.count(
            "SELECT count(*) FROM response WHERE person_id = $1",
            guest.person
        )
        .await,
        0
    );
}

#[sqlx::test]
async fn a_return_token_works_only_once_and_a_wrong_one_is_refused(pool: PgPool) {
    let w = World::new(pool).await;
    let guest = w.appointment_guest("Gast").await;

    assert_eq!(
        w.claim(json!({ "return_token": "falsch" })).await,
        Err(not_found())
    );
    assert_eq!(
        w.claim(json!({ "return_token": GuestToken::from_value("x").as_str() }))
            .await,
        Err(not_found())
    );
    w.claim(json!({ "return_token": guest.return_token }))
        .await
        .unwrap();
    assert_eq!(
        w.claim(json!({ "return_token": guest.return_token })).await,
        Err(not_found())
    );
}

#[sqlx::test]
async fn an_ended_link_makes_the_return_token_useless(pool: PgPool) {
    let w = World::new(pool).await;
    let guest = w.appointment_guest("Gast").await;
    sqlx::query("UPDATE invite_link SET revoked_at = now() WHERE id = $1")
        .bind(guest.link)
        .execute(&w.pool)
        .await
        .unwrap();

    assert_eq!(
        w.claim(json!({ "return_token": guest.return_token })).await,
        Err(not_found())
    );
    assert!(!w.has_access(&w.account, w.appointment).await);
}

#[sqlx::test]
async fn exactly_one_token_is_required(pool: PgPool) {
    let w = World::new(pool).await;
    let expected = json!({
        "code": "validation_error",
        "params": { "field": "token", "reason": "exactly_one" },
    });

    assert_eq!(w.claim(json!({})).await, Err(expected.clone()));
    assert_eq!(
        w.claim(json!({ "return_token": "a", "link_token": "b" }))
            .await,
        Err(expected)
    );
}

#[sqlx::test]
async fn a_guest_caller_is_refused(pool: PgPool) {
    let w = World::new(pool).await;
    let link = w.link(json!({ "appointment_id": w.appointment })).await;
    let token = InviteToken::from_fragment(link["token"].as_str().unwrap());
    let mut conn = w.pool.acquire().await.unwrap();
    let found = find_valid(&mut conn, &token).await.unwrap().unwrap();
    drop(conn);
    let (cookie, return_token) = w.store.join(&found, "Gast").await.unwrap();
    let guest = w.store.resolve(&cookie).await.unwrap().unwrap();

    let result = call(
        &w.frame,
        &guest,
        "guest.claim",
        json!({ "return_token": return_token.as_str() }),
    )
    .await;

    assert_eq!(result, Err(not_found()));
}

#[sqlx::test]
async fn a_team_guest_makes_the_account_a_member_and_the_guest_loses_the_membership(pool: PgPool) {
    let w = World::new(pool).await;
    let link = w.link(json!({ "team_id": w.team })).await;
    let guest = w.guest_of(&link, "Gast").await;
    w.respond(guest.person, w.appointment, "declined").await;

    let result = w
        .claim(json!({ "return_token": guest.return_token }))
        .await
        .unwrap();

    assert_eq!(result["team_id"], json!(w.team));
    assert_eq!(result["appointment_id"], Value::Null);
    assert_eq!(result["responses_taken_over"], 1);
    let account = w.account.id().uuid();
    assert!(w.is_member(account, w.team).await);
    assert!(!w.is_member(guest.person, w.team).await);
    assert_eq!(
        w.status_of(account, w.appointment).await.as_deref(),
        Some("declined")
    );
    assert_eq!(
        w.count(
            "SELECT count(*) FROM history WHERE action = 'team.member_add' AND object_id = $1",
            w.team
        )
        .await,
        1
    );
}

#[sqlx::test]
async fn a_sub_team_guest_cannot_be_claimed_and_nothing_changes(pool: PgPool) {
    let w = World::new(pool).await;
    let link = w.link(json!({ "team_id": w.sub_team })).await;
    let guest = w.guest_of(&link, "Gast").await;
    w.respond(guest.person, w.appointment, "accepted").await;

    let result = w.claim(json!({ "return_token": guest.return_token })).await;

    assert_eq!(
        result,
        Err(json!({
            "code": "validation_error",
            "params": { "field": "return_token", "reason": "guests_only" },
        }))
    );
    assert_eq!(
        w.count(
            "SELECT count(*) FROM guest WHERE person_id = $1",
            guest.person
        )
        .await,
        1
    );
    assert_eq!(
        w.status_of(guest.person, w.appointment).await.as_deref(),
        Some("accepted")
    );
    assert!(!w.is_member(w.account.id().uuid(), w.sub_team).await);
}

#[sqlx::test]
async fn an_appointment_link_token_gives_access_without_a_guest_identity(pool: PgPool) {
    let w = World::new(pool).await;
    let link = w.link(json!({ "appointment_id": w.appointment })).await;

    let result = w
        .claim(json!({ "link_token": link["token"] }))
        .await
        .unwrap();

    assert_eq!(
        result,
        json!({
            "team_id": null,
            "appointment_id": w.appointment,
            "responses_taken_over": 0,
            "responses_dropped": 0,
        })
    );
    assert!(w.has_access(&w.account, w.appointment).await);
    assert!(!w.is_member(w.account.id().uuid(), w.team).await);
}

#[sqlx::test]
async fn a_team_link_token_joins_a_root_team_and_refuses_a_sub_team(pool: PgPool) {
    let w = World::new(pool).await;
    let root = w.link(json!({ "team_id": w.team })).await;
    let sub = w.link(json!({ "team_id": w.sub_team })).await;

    assert_eq!(
        w.claim(json!({ "link_token": sub["token"] })).await,
        Err(json!({
            "code": "validation_error",
            "params": { "field": "link_token", "reason": "guests_only" },
        }))
    );
    w.claim(json!({ "link_token": root["token"] }))
        .await
        .unwrap();
    assert!(w.is_member(w.account.id().uuid(), w.team).await);
}

#[sqlx::test]
async fn an_unknown_link_token_is_not_found_and_gives_no_access(pool: PgPool) {
    let w = World::new(pool).await;
    let link = w.link(json!({ "appointment_id": w.appointment })).await;
    call(
        &w.frame,
        &w.owner,
        "invite_link.revoke",
        json!({ "link_id": link["id"] }),
    )
    .await
    .unwrap();

    assert_eq!(
        w.claim(json!({ "link_token": link["token"] })).await,
        Err(not_found())
    );
    assert_eq!(
        w.claim(json!({ "link_token": "unbekannt" })).await,
        Err(not_found())
    );
    assert!(!w.has_access(&w.account, w.appointment).await);
}

#[sqlx::test]
async fn a_dry_run_changes_nothing(pool: PgPool) {
    let w = World::new(pool).await;
    let guest = w.appointment_guest("Gast").await;
    w.respond(guest.person, w.appointment, "accepted").await;

    w.frame
        .execute(
            &w.account,
            "guest.claim",
            json!({ "return_token": guest.return_token }),
            Uuid::new_v4(),
            Run::DryRun,
        )
        .await
        .unwrap();

    assert_eq!(
        w.count(
            "SELECT count(*) FROM guest WHERE person_id = $1",
            guest.person
        )
        .await,
        1
    );
    assert!(!w.has_access(&w.account, w.appointment).await);
}

#[test]
fn operation_schema_snapshot() {
    let operations = Frame::describe();
    let found = operations
        .as_array()
        .unwrap()
        .iter()
        .find(|operation| operation["name"] == "guest.claim")
        .unwrap();
    insta::assert_json_snapshot!(found);
}
