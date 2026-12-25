//! Planer der Termin-Ereignisse (#251, M-004) über `notification.plan` gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use chronos_core::{ActorKind, Environment, Frame, Principal, Run};
use chronos_domain::teams::{is_member, person_members_of};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

/// Team „Chor“ mit Unter-Team „Alt“; der Auslöser und `parent_member` sind im Team, `child_member`
/// nur im Unter-Team (und damit kein Empfänger), `outsider` nirgends.
struct World {
    frame: Frame,
    pool: PgPool,
    actor: Principal,
    parent_member: Principal,
    child_member: Principal,
    outsider: Principal,
    team: Uuid,
}

async fn world(pool: PgPool) -> World {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let actor = frame.test_actor(ActorKind::Person).await.unwrap();
    let parent_member = frame.test_actor(ActorKind::Person).await.unwrap();
    let child_member = frame.test_actor(ActorKind::Person).await.unwrap();
    let outsider = frame.test_actor(ActorKind::Person).await.unwrap();
    let team = insert_team(&pool, "Chor", None).await;
    let child = insert_team(&pool, "Alt", Some(team)).await;
    insert_membership(&pool, &actor, team).await;
    insert_membership(&pool, &parent_member, team).await;
    insert_membership(&pool, &child_member, child).await;
    sqlx::query("UPDATE person SET display_name = 'Ada' WHERE id = $1")
        .bind(actor.id().uuid())
        .execute(&pool)
        .await
        .unwrap();
    for person in [&actor, &parent_member, &child_member, &outsider] {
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
        actor,
        parent_member,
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

    async fn create(&self) -> String {
        let created = self
            .run(
                &self.actor,
                "appointment.create",
                json!({
                    "team_id": self.team,
                    "kind": "meeting",
                    "title": "Probe",
                    "description": "Bitte Noten mitbringen",
                    "location": "Aula",
                    "time_zone": "America/New_York",
                    "starts_local": "2027-07-01T12:30",
                    "ends_local": "2027-07-01T14:00",
                }),
            )
            .await;
        created["id"].as_str().unwrap().to_owned()
    }

    async fn update(&self, id: &str, changes: Value) {
        let mut params = changes;
        params["id"] = json!(id);
        self.run(&self.actor, "appointment.update", params).await;
    }

    async fn last_event(&self, name: &str) -> i64 {
        sqlx::query_scalar("SELECT max(id) FROM outbox WHERE event = $1")
            .bind(name)
            .fetch_one(&self.pool)
            .await
            .unwrap()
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

    async fn rows(&self, event: i64) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM notification WHERE event_id = $1")
            .bind(event)
            .fetch_one(&self.pool)
            .await
            .unwrap()
    }
}

#[sqlx::test]
async fn a_new_appointment_goes_to_the_members_of_team_and_subteam_but_not_to_the_actor(
    pool: PgPool,
) {
    let world = world(pool).await;
    let id = world.create().await;
    let event = world.last_event("appointment.created").await;

    let summary = world.plan(event).await;

    assert_eq!(summary["planned"], 1);
    assert_eq!(world.recipients(event).await, world.expected());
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
        ("appointment.created", "push", world.actor.id().uuid())
    );
    assert_eq!(
        params,
        json!({
            "appointment_id": id,
            "title": "Probe",
            "starts_at": "2027-07-01T16:30:00Z",
            "ends_at": "2027-07-01T18:00:00Z",
            "location": "Aula",
            "time_zone": "America/New_York",
            "kind": "meeting",
            "changed": [],
            "time_changed": false,
            "actor": "Ada",
            "actor_known": true,
            "team": "Chor",
            "url": format!("/termine/{id}"),
        })
    );
    assert!(
        !params.to_string().contains("Noten"),
        "keine Beschreibung in den Parametern"
    );

    let again = world.plan(event).await;
    assert_eq!(
        (again["planned"].clone(), again["existing"].clone()),
        (json!(0), json!(1))
    );
    assert_eq!(world.rows(event).await, 1);
}

#[sqlx::test]
async fn an_actor_without_a_name_is_marked_unknown(pool: PgPool) {
    let world = world(pool).await;
    sqlx::query("UPDATE person SET display_name = NULL WHERE id = $1")
        .bind(world.actor.id().uuid())
        .execute(&world.pool)
        .await
        .unwrap();
    world.create().await;
    let event = world.last_event("appointment.created").await;

    world.plan(event).await;

    let params: Value = sqlx::query_scalar("SELECT params FROM notification WHERE event_id = $1")
        .bind(event)
        .fetch_one(&world.pool)
        .await
        .unwrap();
    assert_eq!(
        (params["actor"].clone(), params["actor_known"].clone()),
        (json!(""), json!(false))
    );
}

#[sqlx::test]
async fn a_visible_change_notifies_and_a_move_carries_the_previous_times(pool: PgPool) {
    let world = world(pool).await;
    let id = world.create().await;

    world.update(&id, json!({ "location": "Foyer" })).await;
    let located = world.last_event("appointment.updated").await;
    world.plan(located).await;
    assert_eq!(world.recipients(located).await, world.expected());
    let located_params: Value =
        sqlx::query_scalar("SELECT params FROM notification WHERE event_id = $1 LIMIT 1")
            .bind(located)
            .fetch_one(&world.pool)
            .await
            .unwrap();
    assert_eq!(located_params["time_changed"], false);

    world
        .update(&id, json!({ "ends_local": "2027-07-01T14:30" }))
        .await;
    let ended = world.last_event("appointment.updated").await;
    world.plan(ended).await;
    let end_only: Value =
        sqlx::query_scalar("SELECT params FROM notification WHERE event_id = $1 LIMIT 1")
            .bind(ended)
            .fetch_one(&world.pool)
            .await
            .unwrap();
    assert_eq!(end_only["time_changed"], false, "nur das Ende geändert");

    world
        .update(
            &id,
            json!({ "starts_local": "2027-07-01T13:30", "ends_local": "2027-07-01T15:00" }),
        )
        .await;
    let moved = world.last_event("appointment.updated").await;
    world.plan(moved).await;
    assert_eq!(world.recipients(moved).await, world.expected());
    let (kind, params): (String, Value) = sqlx::query_as(
        "SELECT kind, params FROM notification WHERE event_id = $1 AND recipient = $2",
    )
    .bind(moved)
    .bind(world.parent_member.id().uuid())
    .fetch_one(&world.pool)
    .await
    .unwrap();
    assert_eq!(kind, "appointment.updated");
    assert_eq!(params["starts_at"], "2027-07-01T17:30:00Z");
    assert_eq!(params["previous_starts_at"], "2027-07-01T16:30:00Z");
    assert_eq!(params["previous_ends_at"], "2027-07-01T18:30:00Z");
    assert_eq!(params["time_changed"], true);
    assert_eq!(params["changed"], json!(["starts_at", "ends_at"]));
    assert_eq!(params["location"], "Foyer");
}

impl World {
    async fn respond(&self, person: &Principal, appointment: &str, status: &str) {
        self.run(
            person,
            "response.set",
            json!({ "appointment_id": appointment, "status": status }),
        )
        .await;
    }

    async fn move_and_plan(&self, appointment: &str, starts_local: &str) -> i64 {
        self.update(appointment, json!({ "starts_local": starts_local }))
            .await;
        let event = self.last_event("appointment.updated").await;
        self.plan(event).await;
        event
    }
}

#[sqlx::test]
async fn a_move_skips_declined_members_but_keeps_open_and_accepted_ones(pool: PgPool) {
    let world = world(pool).await;
    let accepted = world.frame.test_actor(ActorKind::Person).await.unwrap();
    let open = world.frame.test_actor(ActorKind::Person).await.unwrap();
    insert_membership(&world.pool, &accepted, world.team).await;
    insert_membership(&world.pool, &open, world.team).await;
    let id = world.create().await;
    world.respond(&world.parent_member, &id, "declined").await;
    world.respond(&accepted, &id, "accepted").await;

    let event = world.move_and_plan(&id, "2027-07-01T13:30").await;

    let mut expected = vec![accepted.id().uuid(), open.id().uuid()];
    expected.sort_unstable();
    assert_eq!(world.recipients(event).await, expected);
}

#[sqlx::test]
async fn a_declined_member_still_gets_the_invitation_and_the_cancellation(pool: PgPool) {
    let world = world(pool).await;
    let id = world.create().await;
    let created = world.last_event("appointment.created").await;
    world.respond(&world.parent_member, &id, "declined").await;
    world.plan(created).await;
    assert_eq!(world.recipients(created).await, world.expected());

    world
        .run(&world.actor, "appointment.cancel", json!({ "id": id }))
        .await;
    let cancelled = world.last_event("appointment.cancelled").await;
    world.plan(cancelled).await;
    assert_eq!(world.recipients(cancelled).await, world.expected());
}

#[sqlx::test]
async fn a_decline_for_another_appointment_does_not_count(pool: PgPool) {
    let world = world(pool).await;
    let declined_one = world.create().await;
    let other = world.create().await;
    world
        .respond(&world.parent_member, &declined_one, "declined")
        .await;

    let event = world.move_and_plan(&other, "2027-07-01T13:30").await;

    assert_eq!(world.recipients(event).await, world.expected());
}

#[sqlx::test]
async fn a_member_who_declines_after_the_event_is_skipped_at_planning_time(pool: PgPool) {
    let world = world(pool).await;
    let id = world.create().await;
    world
        .update(&id, json!({ "starts_local": "2027-07-01T13:30" }))
        .await;
    let event = world.last_event("appointment.updated").await;
    world.respond(&world.parent_member, &id, "declined").await;

    world.plan(event).await;

    assert!(world.recipients(event).await.is_empty());
}

#[sqlx::test]
async fn a_changed_description_alone_notifies_nobody(pool: PgPool) {
    let world = world(pool).await;
    let id = world.create().await;
    world
        .update(&id, json!({ "description": "Neue Hinweise" }))
        .await;
    let event = world.last_event("appointment.updated").await;

    let summary = world.plan(event).await;

    assert_eq!(
        summary,
        json!({ "planned": 0, "skipped": 0, "existing": 0 })
    );
    assert_eq!(world.rows(event).await, 0);
}

#[sqlx::test]
async fn a_cancelled_appointment_goes_to_all_members(pool: PgPool) {
    let world = world(pool).await;
    let id = world.create().await;
    world
        .run(&world.actor, "appointment.cancel", json!({ "id": id }))
        .await;
    let event = world.last_event("appointment.cancelled").await;

    world.plan(event).await;

    assert_eq!(world.recipients(event).await, world.expected());
    assert!(
        !world
            .recipients(event)
            .await
            .contains(&world.actor.id().uuid()),
        "der Auslöser bekommt nichts"
    );
    let kinds: Vec<String> =
        sqlx::query_scalar("SELECT DISTINCT kind FROM notification WHERE event_id = $1")
            .bind(event)
            .fetch_all(&world.pool)
            .await
            .unwrap();
    assert_eq!(kinds, ["appointment.cancelled"]);
}

#[sqlx::test]
async fn an_appointment_deleted_before_planning_plans_nothing(pool: PgPool) {
    let world = world(pool).await;
    let id = world.create().await;
    let event = world.last_event("appointment.created").await;
    world
        .run(&world.actor, "appointment.delete", json!({ "id": id }))
        .await;

    let summary = world.plan(event).await;

    assert_eq!(
        summary,
        json!({ "planned": 0, "skipped": 0, "existing": 0 })
    );
    assert_eq!(world.rows(event).await, 0);
}

#[sqlx::test]
async fn members_are_derived_by_the_membership_rule_at_planning_time(pool: PgPool) {
    let world = world(pool).await;
    let guest = world.frame.test_actor(ActorKind::Guest).await.unwrap();
    insert_membership(&world.pool, &guest, world.team).await;
    let deleted_child = insert_team(&world.pool, "Weg", Some(world.team)).await;
    insert_membership(&world.pool, &world.outsider, deleted_child).await;
    sqlx::query(
        "UPDATE team SET deleted_at = now(), deletion_group_id = gen_random_uuid() WHERE id = $1",
    )
    .bind(deleted_child)
    .execute(&world.pool)
    .await
    .unwrap();
    world.create().await;
    let event = world.last_event("appointment.created").await;
    let late = world.frame.test_actor(ActorKind::Person).await.unwrap();
    insert_membership(&world.pool, &late, world.team).await;

    world.plan(event).await;

    let mut expected = world.expected();
    expected.push(late.id().uuid());
    expected.sort_unstable();
    assert_eq!(world.recipients(event).await, expected);
    let mut connection = world.pool.acquire().await.unwrap();
    let mut by_rule = Vec::new();
    for person in [
        &world.actor,
        &world.parent_member,
        &world.child_member,
        &world.outsider,
        &late,
    ] {
        if is_member(
            &mut connection,
            person.id(),
            chronos_domain::teams::TeamId::new(world.team),
        )
        .await
        .unwrap()
            && person.id() != world.actor.id()
        {
            by_rule.push(person.id());
        }
    }
    let derived = person_members_of(
        &mut connection,
        chronos_domain::teams::TeamId::new(world.team),
    )
    .await
    .unwrap();
    assert!(by_rule.iter().all(|person| derived.contains(person)));
    assert_eq!(derived.len(), by_rule.len() + 1, "plus der Auslöser");
    assert!(!derived.contains(&guest.id()), "Gäste sind keine Empfänger");
}
