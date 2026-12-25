//! Operationen `guest.set_email`, `guest.clear_email`, `guest.push_subscription_add` und
//! `guest.push_subscription_remove` (#522) über den Rahmen gegen echtes PostgreSQL, mit Gästen
//! aus dem `GuestStore` (nur sie tragen einen Link).
//! Voraussetzung: `DATABASE_URL` und `DATABASE_URL_APP`.

use chronos_core::guest::GuestStore;
use chronos_core::invite_links::find_valid;
use chronos_core::invite_token::InviteToken;
use chronos_core::{ActorKind, Environment, Frame, Principal, Run};
use chronos_domain::teams::create_team;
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

fn subscription(endpoint: &str) -> Value {
    json!({ "endpoint": endpoint, "p256dh": "SECRET-P256DH", "auth": "SECRET-AUTH", "user_agent": "Firefox" })
}

struct World {
    pool: PgPool,
    frame: Frame,
    store: GuestStore,
    team: Uuid,
    creator: Uuid,
}

/// Ein Gast samt der Kennung seines Links.
struct Guest {
    principal: Principal,
    link: Uuid,
}

impl World {
    async fn new(pool: PgPool) -> Self {
        let mut conn = pool.acquire().await.unwrap();
        let team = create_team(&mut conn, "Chor", None)
            .await
            .unwrap()
            .id
            .uuid();
        let creator: Uuid =
            sqlx::query_scalar("INSERT INTO person (kind) VALUES ('person') RETURNING id")
                .fetch_one(&mut *conn)
                .await
                .unwrap();
        drop(conn);
        Self {
            frame: Frame::new(pool.clone(), Environment::Test),
            store: GuestStore::new(pool.clone()),
            pool,
            team,
            creator,
        }
    }

    /// Neuer Team-Link und ein Gast, der ihm beigetreten ist.
    async fn guest(&self, name: &str) -> Guest {
        let token = InviteToken::generate().unwrap();
        sqlx::query(
            "INSERT INTO invite_link (kind, team_id, token_hash, created_by, expires_at) \
             VALUES ('team', $1, $2, $3, '2096-01-01T00:00:00Z')",
        )
        .bind(self.team)
        .bind(token.hash().as_slice())
        .bind(self.creator)
        .execute(&self.pool)
        .await
        .unwrap();
        let mut conn = self.pool.acquire().await.unwrap();
        let link = find_valid(&mut conn, &token).await.unwrap().unwrap();
        drop(conn);
        let (cookie, _) = self.store.join(&link, name).await.unwrap();
        let principal = self.store.resolve(&cookie).await.unwrap().unwrap();
        Guest {
            principal,
            link: link.id.uuid(),
        }
    }

    async fn set_email(&self, guest: &Guest, email: &str) -> Result<Value, Value> {
        call(
            &self.frame,
            &guest.principal,
            "guest.set_email",
            json!({ "email": email }),
        )
        .await
    }

    async fn add(&self, guest: &Guest, endpoint: &str) -> Result<Value, Value> {
        call(
            &self.frame,
            &guest.principal,
            "guest.push_subscription_add",
            subscription(endpoint),
        )
        .await
    }

    async fn revoke(&self, guest: &Guest) {
        sqlx::query("UPDATE invite_link SET revoked_at = now() WHERE id = $1")
            .bind(guest.link)
            .execute(&self.pool)
            .await
            .unwrap();
    }

    async fn expire(&self, guest: &Guest) {
        sqlx::query(
            "UPDATE invite_link SET expires_at = now() - interval '1 second' WHERE id = $1",
        )
        .bind(guest.link)
        .execute(&self.pool)
        .await
        .unwrap();
    }

    async fn subscriptions(&self) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM push_subscription")
            .fetch_one(&self.pool)
            .await
            .unwrap()
    }

    async fn email_of(&self, guest: &Guest) -> (Option<String>, bool) {
        sqlx::query_as(
            "SELECT notify_email, notify_email_confirmed_at IS NOT NULL FROM person WHERE id = $1",
        )
        .bind(guest.principal.id().uuid())
        .fetch_one(&self.pool)
        .await
        .unwrap()
    }
}

#[sqlx::test]
async fn a_guest_sets_changes_and_clears_the_address(pool: PgPool) {
    let w = World::new(pool).await;
    let guest = w.guest("Anna").await;

    let set = w.set_email(&guest, "  anna@example.org ").await.unwrap();
    assert_eq!(
        set,
        json!({ "email": "anna@example.org", "email_confirmed": false, "push_count": 0 })
    );

    let changed = w.set_email(&guest, "neu@example.org").await.unwrap();
    assert_eq!(changed["email"], "neu@example.org");
    assert_eq!(changed["email_confirmed"], false);
    assert_eq!(
        w.email_of(&guest).await,
        (Some("neu@example.org".to_owned()), false)
    );

    let cleared = call(&w.frame, &guest.principal, "guest.clear_email", json!({}))
        .await
        .unwrap();
    assert_eq!(
        cleared,
        json!({ "email": null, "email_confirmed": false, "push_count": 0 })
    );
    let again = call(&w.frame, &guest.principal, "guest.clear_email", json!({}))
        .await
        .unwrap();
    assert_eq!(again, cleared);
    assert_eq!(w.email_of(&guest).await, (None, false));
}

#[sqlx::test]
async fn a_changed_address_is_unconfirmed_and_requests_the_confirmation_mail(pool: PgPool) {
    let w = World::new(pool).await;
    let guest = w.guest("Anna").await;
    w.set_email(&guest, "anna@example.org").await.unwrap();
    sqlx::query("UPDATE person SET notify_email_confirmed_at = now() WHERE id = $1")
        .bind(guest.principal.id().uuid())
        .execute(&w.pool)
        .await
        .unwrap();

    let changed = w.set_email(&guest, "anna@example.org").await.unwrap();

    assert_eq!(changed["email_confirmed"], false);
    let requested: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM outbox WHERE event = 'person.email_confirmation_requested'",
    )
    .fetch_one(&w.pool)
    .await
    .unwrap();
    assert_eq!(requested, 2);
}

#[sqlx::test]
async fn an_invalid_address_is_a_validation_error_and_changes_nothing(pool: PgPool) {
    let w = World::new(pool).await;
    let guest = w.guest("Anna").await;
    w.set_email(&guest, "anna@example.org").await.unwrap();

    for (address, reason) in [("", "empty"), ("keine-adresse", "invalid")] {
        let error = w.set_email(&guest, address).await.unwrap_err();
        assert_eq!(
            error,
            json!({ "code": "validation_error", "params": { "field": "email", "reason": reason } })
        );
    }
    assert_eq!(
        w.email_of(&guest).await,
        (Some("anna@example.org".to_owned()), false)
    );
}

#[sqlx::test]
async fn history_and_outbox_never_contain_the_address_and_name_the_guest_as_actor(pool: PgPool) {
    let w = World::new(pool).await;
    let guest = w.guest("Anna").await;

    w.set_email(&guest, "geheim.adresse@example.org")
        .await
        .unwrap();
    w.add(&guest, "https://push.example/geheim").await.unwrap();

    let dump: String = sqlx::query_scalar(
        "SELECT coalesce(string_agg(h::text, ' '), '') || coalesce((SELECT string_agg(o::text, ' ') FROM outbox o), '') FROM history h",
    )
    .fetch_one(&w.pool)
    .await
    .unwrap();
    for secret in ["geheim", "SECRET"] {
        assert!(!dump.contains(secret), "{dump}");
    }
    let actions: Vec<(String, Uuid)> =
        sqlx::query_as("SELECT action, actor FROM history ORDER BY id")
            .fetch_all(&w.pool)
            .await
            .unwrap();
    let guest_id = guest.principal.id().uuid();
    for action in ["guest.set_email", "guest.push_subscription_add"] {
        assert!(
            actions.contains(&(action.to_owned(), guest_id)),
            "{actions:?}"
        );
    }
}

#[sqlx::test]
async fn a_guest_adds_and_removes_a_subscription(pool: PgPool) {
    let w = World::new(pool).await;
    let guest = w.guest("Anna").await;

    let added = w.add(&guest, "https://push.example/a").await.unwrap();
    assert_eq!(w.subscriptions().await, 1);
    let owner: Uuid = sqlx::query_scalar("SELECT person FROM push_subscription")
        .fetch_one(&w.pool)
        .await
        .unwrap();
    assert_eq!(owner, guest.principal.id().uuid());

    let removed = call(
        &w.frame,
        &guest.principal,
        "guest.push_subscription_remove",
        json!({ "id": added["id"] }),
    )
    .await
    .unwrap();
    assert_eq!(removed, json!({ "id": added["id"] }));
    assert_eq!(w.subscriptions().await, 0);
}

#[sqlx::test]
async fn an_invalid_subscription_is_a_validation_error(pool: PgPool) {
    let w = World::new(pool).await;
    let guest = w.guest("Anna").await;

    let error = w.add(&guest, "http://push.example/a").await.unwrap_err();

    assert_eq!(
        error,
        json!({ "code": "validation_error", "params": { "field": "endpoint", "reason": "not_https" } })
    );
    assert_eq!(w.subscriptions().await, 0);
}

#[sqlx::test]
async fn a_guest_cannot_remove_the_subscription_of_another_guest_or_a_member(pool: PgPool) {
    let w = World::new(pool).await;
    let anna = w.guest("Anna").await;
    let ben = w.guest("Ben").await;
    let member = w.frame.test_actor(ActorKind::Person).await.unwrap();
    let own = w.add(&anna, "https://push.example/anna").await.unwrap();
    let members = call(
        &w.frame,
        &member,
        "push_subscription.add",
        subscription("https://push.example/member"),
    )
    .await
    .unwrap();

    for id in [&own["id"], &members["id"], &json!(Uuid::new_v4())] {
        let error = call(
            &w.frame,
            &ben.principal,
            "guest.push_subscription_remove",
            json!({ "id": id }),
        )
        .await
        .unwrap_err();
        assert_eq!(error, not_found());
    }
    assert_eq!(w.subscriptions().await, 2);
}

#[sqlx::test]
async fn an_endpoint_of_someone_else_is_taken(pool: PgPool) {
    let w = World::new(pool).await;
    let anna = w.guest("Anna").await;
    let ben = w.guest("Ben").await;
    w.add(&anna, "https://push.example/a").await.unwrap();

    let error = w.add(&ben, "https://push.example/a").await.unwrap_err();

    assert_eq!(
        error,
        json!({ "code": "validation_error", "params": { "field": "endpoint", "reason": "taken" } })
    );
}

#[sqlx::test]
async fn the_guest_sees_the_subscription_count_but_accounts_do_not_reach_the_guest(pool: PgPool) {
    let w = World::new(pool).await;
    let guest = w.guest("Anna").await;
    w.add(&guest, "https://push.example/a").await.unwrap();

    let set = w.set_email(&guest, "anna@example.org").await.unwrap();

    assert_eq!(set["push_count"], 1);
    for operation in [
        "person.set_email",
        "person.clear_email",
        "person.notification_targets",
        "push_subscription.list",
    ] {
        let params = if operation == "person.set_email" {
            json!({ "email": "x@example.org" })
        } else {
            json!({})
        };
        let error = call(&w.frame, &guest.principal, operation, params)
            .await
            .unwrap_err();
        assert_eq!(error, not_found(), "{operation}");
    }
}

#[sqlx::test]
async fn persons_and_guests_without_a_link_do_not_reach_the_operations(pool: PgPool) {
    let w = World::new(pool).await;
    let person = w.frame.test_actor(ActorKind::Person).await.unwrap();
    let unbound = w.frame.test_actor(ActorKind::Guest).await.unwrap();

    for caller in [&person, &unbound] {
        let calls = [
            ("guest.set_email", json!({ "email": "a@example.org" })),
            ("guest.clear_email", json!({})),
            (
                "guest.push_subscription_add",
                subscription("https://push.example/a"),
            ),
            (
                "guest.push_subscription_remove",
                json!({ "id": Uuid::new_v4() }),
            ),
        ];
        for (operation, params) in calls {
            let error = call(&w.frame, caller, operation, params).await.unwrap_err();
            assert_eq!(error, not_found(), "{operation}");
        }
    }
    assert_eq!(w.subscriptions().await, 0);
    let rule = w.frame.test_actor(ActorKind::Rule).await.unwrap();
    let error = call(&w.frame, &rule, "guest.clear_email", json!({}))
        .await
        .unwrap_err();
    assert_eq!(error, not_found());
}

#[sqlx::test]
async fn a_revoked_or_expired_link_ends_every_operation(pool: PgPool) {
    let w = World::new(pool).await;
    let revoked = w.guest("Anna").await;
    let expired = w.guest("Ben").await;
    let subscription_id = w.add(&revoked, "https://push.example/a").await.unwrap()["id"].clone();
    w.set_email(&revoked, "anna@example.org").await.unwrap();
    w.revoke(&revoked).await;
    w.expire(&expired).await;

    for guest in [&revoked, &expired] {
        let calls = [
            ("guest.set_email", json!({ "email": "neu@example.org" })),
            ("guest.clear_email", json!({})),
            (
                "guest.push_subscription_add",
                subscription("https://push.example/b"),
            ),
            (
                "guest.push_subscription_remove",
                json!({ "id": subscription_id }),
            ),
        ];
        for (operation, params) in calls {
            let error = call(&w.frame, &guest.principal, operation, params)
                .await
                .unwrap_err();
            assert_eq!(error, not_found(), "{operation}");
        }
    }
    assert_eq!(w.subscriptions().await, 1);
    assert_eq!(
        w.email_of(&revoked).await,
        (Some("anna@example.org".to_owned()), false)
    );
}

#[sqlx::test]
async fn an_anonymised_guest_is_refused(pool: PgPool) {
    let w = World::new(pool).await;
    let guest = w.guest("Anna").await;
    sqlx::query("DELETE FROM guest WHERE person_id = $1")
        .bind(guest.principal.id().uuid())
        .execute(&w.pool)
        .await
        .unwrap();

    let error = w.set_email(&guest, "anna@example.org").await.unwrap_err();

    assert_eq!(error, not_found());
}
