//! Planer für `message.posted` (#424, M-004) über `notification.plan` gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

// Bindet `chronos-domain` ein, damit die Operationen im Verzeichnis der Operationen stehen.
use chronos_core::{ActorKind, Environment, Frame, Principal, Run};
use chronos_domain as _;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

const SECRET_TEXT: &str = "Geheimer Nachrichtentext";

/// Team „Chor“ mit Unter-Team „Alt“; die Autorin und `parent_member` sind im Team,
/// `child_member` nur im Unter-Team (kein Empfänger, seit #481 keine Vererbung), `outsider` nirgends.
struct World {
    frame: Frame,
    pool: PgPool,
    author: Principal,
    parent_member: Principal,
    child_member: Principal,
    outsider: Principal,
    appointment: String,
}

async fn world(pool: PgPool) -> World {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let author = frame.test_actor(ActorKind::Person).await.unwrap();
    let parent_member = frame.test_actor(ActorKind::Person).await.unwrap();
    let child_member = frame.test_actor(ActorKind::Person).await.unwrap();
    let outsider = frame.test_actor(ActorKind::Person).await.unwrap();
    let team = insert_team(&pool, "Chor", None).await;
    let child = insert_team(&pool, "Alt", Some(team)).await;
    insert_membership(&pool, &author, team).await;
    insert_membership(&pool, &parent_member, team).await;
    insert_membership(&pool, &child_member, child).await;
    sqlx::query("UPDATE person SET display_name = 'Ada' WHERE id = $1")
        .bind(author.id().uuid())
        .execute(&pool)
        .await
        .unwrap();
    for person in [&author, &parent_member, &child_member, &outsider] {
        sqlx::query(
            "INSERT INTO push_subscription (person, endpoint, p256dh, auth) VALUES ($1, $2, 'k', 'a')",
        )
        .bind(person.id().uuid())
        .bind(format!("https://push.example/{}", person.id().uuid()))
        .execute(&pool)
        .await
        .unwrap();
    }
    let created = frame
        .execute(
            &author,
            "appointment.create",
            json!({
                "team_id": team,
                "kind": "meeting",
                "title": "Probe",
                "time_zone": "Europe/Berlin",
                "starts_local": "2037-07-01T12:30",
                "ends_local": "2037-07-01T14:00",
            }),
            Uuid::new_v4(),
            Run::Apply,
        )
        .await
        .unwrap()
        .result;
    let appointment = created["id"].as_str().unwrap().to_owned();
    World {
        frame,
        pool,
        author,
        parent_member,
        child_member,
        outsider,
        appointment,
    }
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

impl World {
    async fn run(&self, caller: &Principal, name: &str, params: Value) -> Value {
        self.frame
            .execute(caller, name, params, Uuid::new_v4(), Run::Apply)
            .await
            .unwrap()
            .result
    }

    /// Schreibt als `caller` eine Nachricht und liefert Kennung der Nachricht und des Ereignisses.
    async fn post(&self, caller: &Principal) -> (String, i64) {
        let posted = self
            .run(
                caller,
                "message.post",
                json!({ "appointment_id": self.appointment, "body": SECRET_TEXT }),
            )
            .await;
        let event = sqlx::query_scalar("SELECT max(id) FROM outbox WHERE event = 'message.posted'")
            .fetch_one(&self.pool)
            .await
            .unwrap();
        (posted["id"].as_str().unwrap().to_owned(), event)
    }

    async fn plan(&self, event: i64) -> Value {
        self.frame
            .execute(
                &self.frame.rule_principal(),
                "notification.plan",
                json!({ "event_id": event }),
                Uuid::new_v4(),
                Run::Apply,
            )
            .await
            .unwrap()
            .result
    }

    async fn recipients(&self, event: i64) -> Vec<Uuid> {
        let mut recipients: Vec<Uuid> =
            sqlx::query_scalar("SELECT recipient FROM notification WHERE event_id = $1")
                .bind(event)
                .fetch_all(&self.pool)
                .await
                .unwrap();
        recipients.sort_unstable();
        recipients
    }

    fn expected(&self) -> Vec<Uuid> {
        vec![self.parent_member.id().uuid()]
    }
}

#[sqlx::test]
async fn a_message_goes_once_to_every_member_but_the_author_and_a_repeat_adds_nothing(
    pool: PgPool,
) {
    let world = world(pool).await;
    let (_, event) = world.post(&world.author).await;

    let summary = world.plan(event).await;

    assert_eq!(summary["planned"], 1);
    assert_eq!(world.recipients(event).await, world.expected());
    assert!(
        !world
            .recipients(event)
            .await
            .contains(&world.child_member.id().uuid()),
        "Mitglieder von Unter-Teams erben nicht"
    );
    let (kind, channel, trigger, params): (String, String, Uuid, Value) = sqlx::query_as(
        "SELECT kind, channel, trigger_actor, params FROM notification \
         WHERE event_id = $1 AND recipient = $2",
    )
    .bind(event)
    .bind(world.parent_member.id().uuid())
    .fetch_one(&world.pool)
    .await
    .unwrap();
    assert_eq!(
        (kind.as_str(), channel.as_str(), trigger),
        ("message.posted", "push", world.author.id().uuid())
    );
    assert_eq!(
        params,
        json!({
            "appointment_id": world.appointment,
            "title": "Probe",
            "author": "Ada",
            "author_known": true,
            "team": "Chor",
            "url": format!("/termine/{}", world.appointment),
        })
    );

    let again = world.plan(event).await;
    assert_eq!(
        (again["planned"].clone(), again["existing"].clone()),
        (json!(0), json!(1))
    );
    assert_eq!(world.recipients(event).await, world.expected());
}

#[sqlx::test]
async fn every_message_has_its_own_notification(pool: PgPool) {
    let world = world(pool).await;
    let (_, first) = world.post(&world.author).await;
    let (_, second) = world.post(&world.author).await;

    world.plan(first).await;
    world.plan(second).await;

    assert_ne!(first, second);
    assert_eq!(world.recipients(first).await, world.expected());
    assert_eq!(world.recipients(second).await, world.expected());
}

#[sqlx::test]
async fn a_member_who_writes_is_excluded_and_the_other_author_is_notified(pool: PgPool) {
    let world = world(pool).await;
    let (_, event) = world.post(&world.parent_member).await;

    world.plan(event).await;

    assert_eq!(
        world.recipients(event).await,
        vec![world.author.id().uuid()]
    );
    assert!(
        !world
            .recipients(event)
            .await
            .contains(&world.outsider.id().uuid())
    );
    let params: Value =
        sqlx::query_scalar("SELECT params FROM notification WHERE event_id = $1 LIMIT 1")
            .bind(event)
            .fetch_one(&world.pool)
            .await
            .unwrap();
    assert_eq!(
        (params["author"].clone(), params["author_known"].clone()),
        (json!(""), json!(false)),
        "Autor ohne Anzeigenamen"
    );
}

#[sqlx::test]
async fn the_message_text_is_in_no_parameter(pool: PgPool) {
    let world = world(pool).await;
    let (_, event) = world.post(&world.author).await;

    world.plan(event).await;

    let leaked: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM notification \
         WHERE event_id = $1 AND (params::text LIKE '%' || $2 || '%' OR coalesce(last_error, '') LIKE '%' || $2 || '%')",
    )
    .bind(event)
    .bind(SECRET_TEXT)
    .fetch_one(&world.pool)
    .await
    .unwrap();
    assert_eq!(leaked, 0);
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM notification WHERE event_id = $1")
        .bind(event)
        .fetch_one(&world.pool)
        .await
        .unwrap();
    assert_eq!(rows, 1);
}

#[sqlx::test]
async fn a_message_deleted_before_planning_plans_nothing(pool: PgPool) {
    let world = world(pool).await;
    let (id, event) = world.post(&world.author).await;
    world
        .run(&world.author, "message.delete", json!({ "message_id": id }))
        .await;

    let summary = world.plan(event).await;

    assert_eq!(
        summary,
        json!({ "planned": 0, "skipped": 0, "existing": 0 })
    );
    assert!(world.recipients(event).await.is_empty());
}

#[sqlx::test]
async fn an_appointment_deleted_before_planning_plans_nothing(pool: PgPool) {
    let world = world(pool).await;
    let (_, event) = world.post(&world.author).await;
    world
        .run(
            &world.author,
            "appointment.delete",
            json!({ "id": world.appointment }),
        )
        .await;

    let summary = world.plan(event).await;

    assert_eq!(
        summary,
        json!({ "planned": 0, "skipped": 0, "existing": 0 })
    );
    assert!(world.recipients(event).await.is_empty());
}

#[sqlx::test]
async fn a_system_message_and_a_deleted_team_plan_nothing(pool: PgPool) {
    let world = world(pool).await;
    let (id, event) = world.post(&world.author).await;
    sqlx::query(
        "UPDATE message SET kind = 'system', body = NULL, params = '{}' WHERE id = $1::uuid",
    )
    .bind(&id)
    .execute(&world.pool)
    .await
    .unwrap();
    let empty = json!({ "planned": 0, "skipped": 0, "existing": 0 });

    assert_eq!(world.plan(event).await, empty);

    sqlx::query("UPDATE message SET kind = 'user', body = 'x', params = NULL WHERE id = $1::uuid")
        .bind(&id)
        .execute(&world.pool)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE team SET deleted_at = now(), deletion_group_id = gen_random_uuid() WHERE name = 'Chor'",
    )
    .execute(&world.pool)
    .await
    .unwrap();
    assert_eq!(world.plan(event).await, empty);
    assert!(world.recipients(event).await.is_empty());
}
