//! Planer von `response.reminder` (#507) über `response.remind_due` und `notification.plan`
//! gegen echtes PostgreSQL. Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und
//! `DATABASE_URL_APP`.

use chronos_core::{ActorKind, Environment, Frame, Principal, Run};
use chronos_domain as _;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

/// Team „Chor“ mit Unter-Team „Alt“. `creator` und `member` sind im Team, `child_member` im
/// Unter-Team, `outsider` nirgends. Jede Person hat ein Push-Abo, also genau einen Kanal.
struct World {
    frame: Frame,
    pool: PgPool,
    creator: Principal,
    member: Principal,
    child_member: Principal,
    outsider: Principal,
    team: Uuid,
}

async fn world(pool: PgPool) -> World {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let creator = frame.test_actor(ActorKind::Person).await.unwrap();
    let member = frame.test_actor(ActorKind::Person).await.unwrap();
    let child_member = frame.test_actor(ActorKind::Person).await.unwrap();
    let outsider = frame.test_actor(ActorKind::Person).await.unwrap();
    let team = insert_team(&pool, "Chor", None).await;
    let child = insert_team(&pool, "Alt", Some(team)).await;
    for (person, in_team) in [(&creator, team), (&member, team), (&child_member, child)] {
        sqlx::query("INSERT INTO membership (person_id, team_id) VALUES ($1, $2)")
            .bind(person.id().uuid())
            .bind(in_team)
            .execute(&pool)
            .await
            .unwrap();
    }
    for person in [&creator, &member, &child_member, &outsider] {
        sqlx::query(
            "INSERT INTO push_subscription (person, endpoint, p256dh, auth) VALUES ($1, $2, 'k', 'a')",
        )
        .bind(person.id().uuid())
        .bind(format!("https://push.example/{}", person.id().uuid()))
        .execute(&pool)
        .await
        .unwrap();
    }
    World {
        frame,
        pool,
        creator,
        member,
        child_member,
        outsider,
        team,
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

impl World {
    /// Treffen, das in `hours` Stunden beginnt (Datenbankuhr).
    async fn meeting(&self, title: &str, hours: i32) -> Uuid {
        sqlx::query_scalar(
            "INSERT INTO appointment (team_id, kind, title, starts_at, ends_at, time_zone) \
             VALUES ($1, 'meeting', $2, now() + make_interval(hours => $3), \
                     now() + make_interval(hours => $3 + 1), 'Europe/Berlin') RETURNING id",
        )
        .bind(self.team)
        .bind(title)
        .bind(hours)
        .fetch_one(&self.pool)
        .await
        .unwrap()
    }

    async fn answer(&self, person: &Principal, appointment: Uuid, status: &str) {
        sqlx::query("INSERT INTO response (appointment_id, person_id, status) VALUES ($1, $2, $3)")
            .bind(appointment)
            .bind(person.id().uuid())
            .bind(status)
            .execute(&self.pool)
            .await
            .unwrap();
    }

    async fn rule(&self, name: &str, params: Value) -> Value {
        self.frame
            .execute(
                &self.frame.rule_principal(),
                name,
                params,
                Uuid::new_v4(),
                Run::Apply,
            )
            .await
            .unwrap()
            .result
    }

    /// Trägt die Erinnerungen ein und plant das Ereignis; liefert dessen Kennung.
    async fn remind_and_plan(&self) -> i64 {
        self.rule("response.remind_due", json!({})).await;
        let event = self.last_event().await;
        self.rule("notification.plan", json!({ "event_id": event }))
            .await;
        event
    }

    async fn last_event(&self) -> i64 {
        sqlx::query_scalar("SELECT max(id) FROM outbox WHERE event = 'response.reminder'")
            .fetch_one(&self.pool)
            .await
            .unwrap()
    }

    /// Empfänger mit den Parametern ihrer Nachricht.
    async fn messages(&self, event: i64) -> Vec<(Uuid, Value)> {
        sqlx::query_as(
            "SELECT recipient, params FROM notification WHERE event_id = $1 ORDER BY recipient",
        )
        .bind(event)
        .fetch_all(&self.pool)
        .await
        .unwrap()
    }

    fn sorted(people: &[&Principal]) -> Vec<Uuid> {
        let mut ids: Vec<Uuid> = people.iter().map(|p| p.id().uuid()).collect();
        ids.sort_unstable();
        ids
    }
}

fn recipients(messages: &[(Uuid, Value)]) -> Vec<Uuid> {
    messages.iter().map(|(recipient, _)| *recipient).collect()
}

#[sqlx::test]
async fn only_members_without_a_response_are_reminded_including_the_creator_and_subteams(
    pool: PgPool,
) {
    let world = world(pool).await;
    let appointment = world.meeting("Probe", 48).await;
    world.answer(&world.member, appointment, "accepted").await;

    let event = world.remind_and_plan().await;

    let messages = world.messages(event).await;
    assert_eq!(
        recipients(&messages),
        World::sorted(&[&world.creator, &world.child_member])
    );
    assert!(!recipients(&messages).contains(&world.outsider.id().uuid()));
    assert_eq!(
        messages[0].1,
        json!({
            "count": 1, "more": 0, "stage": "days3",
            "title_1": "Probe", "starts_at_1": messages[0].1["starts_at_1"],
            "url": format!("/termine/{appointment}"),
        })
    );
}

#[sqlx::test]
async fn someone_who_declined_gets_nothing(pool: PgPool) {
    let world = world(pool).await;
    let appointment = world.meeting("Probe", 48).await;
    world.answer(&world.creator, appointment, "declined").await;
    world.answer(&world.member, appointment, "accepted").await;
    world
        .answer(&world.child_member, appointment, "accepted")
        .await;

    let event = world.remind_and_plan().await;

    assert!(world.messages(event).await.is_empty());
}

#[sqlx::test]
async fn several_open_appointments_of_a_person_make_one_message_with_the_shortest_stage(
    pool: PgPool,
) {
    let world = world(pool).await;
    let first = world.meeting("Probe 1", 24).await;
    world.meeting("Probe 2", 100).await;
    let answered = world.meeting("Probe 3", 120).await;
    world.meeting("Probe 4", 140).await;
    world.meeting("Probe 5", 150).await;
    world.answer(&world.member, answered, "accepted").await;
    world.answer(&world.member, first, "declined").await;

    let event = world.remind_and_plan().await;

    let messages = world.messages(event).await;
    let of = |person: &Principal| {
        &messages
            .iter()
            .find(|(recipient, _)| *recipient == person.id().uuid())
            .unwrap()
            .1
    };
    // Die Person ohne Antworten hat fünf offene Termine in einer Nachricht, die ersten drei
    // nach Beginn sortiert.
    let all_open = of(&world.child_member);
    assert_eq!(all_open["count"], 5);
    assert_eq!(all_open["more"], 2);
    assert_eq!(all_open["stage"], "days3");
    assert_eq!(all_open["title_1"], "Probe 1");
    assert_eq!(all_open["title_2"], "Probe 2");
    assert_eq!(all_open["title_3"], "Probe 3");
    assert_eq!(all_open["url"], "/termine");
    // Das Mitglied hat nur noch Probe 2, 4 und 5 offen; Probe 1 und 3 sind beantwortet.
    let partly = of(&world.member);
    assert_eq!(partly["count"], 3);
    assert_eq!(partly["title_1"], "Probe 2");
    assert_eq!(partly["stage"], "week");
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM notification WHERE event_id = $1")
        .bind(event)
        .fetch_one(&world.pool)
        .await
        .unwrap();
    assert_eq!(rows, 3, "one row per person and channel");
}

#[sqlx::test]
async fn a_single_open_appointment_links_to_it_and_several_link_to_the_list(pool: PgPool) {
    let world = world(pool).await;
    let first = world.meeting("Probe 1", 100).await;
    let second = world.meeting("Probe 2", 110).await;
    world.answer(&world.member, second, "accepted").await;

    let event = world.remind_and_plan().await;

    let messages = world.messages(event).await;
    let of = |person: &Principal| {
        messages
            .iter()
            .find(|(recipient, _)| *recipient == person.id().uuid())
            .unwrap()
            .1["url"]
            .clone()
    };
    assert_eq!(of(&world.member), json!(format!("/termine/{first}")));
    assert_eq!(of(&world.creator), json!("/termine"));
}

#[sqlx::test]
async fn appointments_that_changed_since_the_event_drop_out_when_planning(pool: PgPool) {
    let world = world(pool).await;
    let cancelled = world.meeting("Abgesagt", 48).await;
    let deleted = world.meeting("Gelöscht", 48).await;
    let started = world.meeting("Begonnen", 48).await;
    world.meeting("Bleibt", 48).await;
    world.rule("response.remind_due", json!({})).await;
    let event = world.last_event().await;
    sqlx::query("UPDATE appointment SET status = 'cancelled' WHERE id = $1")
        .bind(cancelled)
        .execute(&world.pool)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE appointment SET deleted_at = now(), deletion_group_id = gen_random_uuid() \
         WHERE id = $1",
    )
    .bind(deleted)
    .execute(&world.pool)
    .await
    .unwrap();
    sqlx::query(
        "UPDATE appointment SET starts_at = now() - interval '1 hour', \
                                ends_at = now() + interval '1 hour' WHERE id = $1",
    )
    .bind(started)
    .execute(&world.pool)
    .await
    .unwrap();

    world
        .rule("notification.plan", json!({ "event_id": event }))
        .await;

    let messages = world.messages(event).await;
    assert_eq!(messages.len(), 3);
    for (_, params) in messages {
        assert_eq!(params["count"], 1);
        assert_eq!(params["title_1"], "Bleibt");
    }
}

#[sqlx::test]
async fn the_delivery_log_names_the_event_and_the_rule_as_trigger(pool: PgPool) {
    let world = world(pool).await;
    world.meeting("Probe", 48).await;

    world.remind_and_plan().await;

    let rows: Vec<(String, String)> =
        sqlx::query_as("SELECT event_name, trigger_actor_kind FROM notification_log")
            .fetch_all(&world.pool)
            .await
            .unwrap();
    assert_eq!(rows.len(), 3);
    for (event, trigger) in rows {
        assert_eq!(event, "response.reminder");
        assert_eq!(trigger, "rule");
    }
}
