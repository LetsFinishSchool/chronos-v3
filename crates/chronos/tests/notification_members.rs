//! Planer der Mitglieder-Ereignisse (#462, M-004) über `notification.plan` gegen echtes
//! PostgreSQL. Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und
//! `DATABASE_URL_APP`.

use chronos_core::{ActorKind, Environment, Frame, Principal, Run};
// Bindet `chronos-domain` ein, damit die Operationen im Verzeichnis stehen.
use chronos_domain::teams::{TeamId, delete_team_tree};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

/// Wurzel-Team „Verein“ mit Unter-Team „Chor“. `ada` (Name „Ada“) löst aus; `ben` und `cem` sind
/// Mitglieder beider Teams, `dora` nur des Vereins, `eli` nur des Chors, `outsider` nirgends.
struct World {
    frame: Frame,
    pool: PgPool,
    ada: Principal,
    ben: Principal,
    cem: Principal,
    dora: Principal,
    eli: Principal,
    outsider: Principal,
    root: Uuid,
    child: Uuid,
}

async fn world(pool: PgPool) -> World {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let mut people = Vec::new();
    for name in ["Ada", "Ben", "Cem", "Dora", "Eli", "Fay"] {
        let person = frame.test_actor(ActorKind::Person).await.unwrap();
        sqlx::query("UPDATE person SET display_name = $2 WHERE id = $1")
            .bind(person.id().uuid())
            .bind(name)
            .execute(&pool)
            .await
            .unwrap();
        people.push(person);
    }
    let [ada, ben, cem, dora, eli, outsider]: [Principal; 6] = people.try_into().ok().unwrap();
    let root = insert_team(&pool, "Verein", None).await;
    let child = insert_team(&pool, "Chor", Some(root)).await;
    for person in [&ada, &ben, &cem, &dora, &eli] {
        insert_membership(&pool, person, root).await;
    }
    for person in [&ada, &ben, &cem, &eli] {
        insert_membership(&pool, person, child).await;
    }
    for person in [&ada, &ben, &cem, &dora, &eli, &outsider] {
        sqlx::query(
            "INSERT INTO push_subscription (person, endpoint, p256dh, auth) VALUES ($1, $2, 'k', 'a')",
        )
        .bind(id(person))
        .bind(format!("https://push.example/{}", id(person)))
        .execute(&pool)
        .await
        .unwrap();
    }
    World {
        frame,
        pool,
        ada,
        ben,
        cem,
        dora,
        eli,
        outsider,
        root,
        child,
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

fn id(person: &Principal) -> Uuid {
    person.id().uuid()
}

fn sorted(mut ids: Vec<Uuid>) -> Vec<Uuid> {
    ids.sort_unstable();
    ids
}

impl World {
    async fn run(&self, caller: &Principal, name: &str, params: Value) -> Value {
        self.frame
            .execute(caller, name, params, Uuid::new_v4(), Run::Apply)
            .await
            .unwrap()
            .result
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
        sorted(
            sqlx::query_scalar("SELECT recipient FROM notification WHERE event_id = $1")
                .bind(event)
                .fetch_all(&self.pool)
                .await
                .unwrap(),
        )
    }

    async fn params(&self, event: i64) -> Value {
        sqlx::query_scalar("SELECT params FROM notification WHERE event_id = $1 LIMIT 1")
            .bind(event)
            .fetch_one(&self.pool)
            .await
            .unwrap()
    }

    async fn add_to_child(&self, adder: &Principal, person: &Principal) {
        self.run(
            adder,
            "team.add_member",
            json!({ "team_id": self.child, "person_id": id(person) }),
        )
        .await;
    }

    async fn remove(&self, caller: &Principal, team: Uuid, person: &Principal) {
        self.run(
            caller,
            "team.remove_member",
            json!({ "team_id": team, "person_id": id(person) }),
        )
        .await;
    }

    async fn leave(&self, caller: &Principal, team: Uuid) {
        self.run(caller, "team.leave", json!({ "team_id": team }))
            .await;
    }
}

#[sqlx::test]
async fn a_direct_add_notifies_only_the_added_person(pool: PgPool) {
    let world = world(pool).await;
    world.add_to_child(&world.ada, &world.dora).await;
    let event = world.last_event("team.member_added").await;

    let summary = world.plan(event).await;

    assert_eq!(summary["planned"], 1);
    assert_eq!(world.recipients(event).await, vec![id(&world.dora)]);
    let (kind, channel, trigger): (String, String, Uuid) =
        sqlx::query_as("SELECT kind, channel, trigger_actor FROM notification WHERE event_id = $1")
            .bind(event)
            .fetch_one(&world.pool)
            .await
            .unwrap();
    assert_eq!(
        (kind.as_str(), channel.as_str(), trigger),
        ("team.member_added", "push", id(&world.ada))
    );
    assert_eq!(
        world.params(event).await,
        json!({
            "team_id": world.child,
            "team": "Chor",
            "person": "Dora",
            "person_known": true,
            "actor": "Ada",
            "actor_known": true,
            "url": format!("/teams/{}", world.child),
        })
    );

    let again = world.plan(event).await;
    assert_eq!(
        (again["planned"].clone(), again["existing"].clone()),
        (json!(0), json!(1))
    );
}

#[sqlx::test]
async fn joining_by_link_notifies_nobody_because_the_person_did_it_themselves(pool: PgPool) {
    let world = world(pool).await;
    let link = world
        .run(
            &world.ada,
            "invite_link.create",
            json!({ "team_id": world.root }),
        )
        .await;
    world
        .run(
            &world.outsider,
            "team_link.redeem",
            json!({ "token": link["token"] }),
        )
        .await;
    let event = world.last_event("team.member_added").await;

    let summary = world.plan(event).await;

    assert_eq!(
        summary,
        json!({ "planned": 0, "skipped": 0, "existing": 0 })
    );
    assert!(world.recipients(event).await.is_empty());
}

#[sqlx::test]
async fn a_removal_goes_to_the_removed_and_the_direct_members_but_not_to_the_remover(pool: PgPool) {
    let world = world(pool).await;
    world.remove(&world.ada, world.child, &world.eli).await;
    let event = world.last_event("team.member_removed").await;

    world.plan(event).await;

    assert_eq!(
        world.recipients(event).await,
        sorted(vec![id(&world.ben), id(&world.cem), id(&world.eli)]),
        "Eli (entfernt), Ben und Cem (übrige Mitglieder des Chors), nicht Ada (Auslöserin), nicht Dora (nur im Verein)"
    );
    let params = world.params(event).await;
    assert_eq!(
        (
            params["team"].clone(),
            params["person"].clone(),
            params["actor"].clone()
        ),
        (json!("Chor"), json!("Eli"), json!("Ada"))
    );
}

#[sqlx::test]
async fn members_of_the_sub_team_do_not_hear_about_the_parent_team_and_the_reverse(pool: PgPool) {
    let world = world(pool).await;
    world.remove(&world.ada, world.root, &world.dora).await;
    let event = world.last_event("team.member_removed").await;

    world.plan(event).await;

    assert_eq!(
        world.recipients(event).await,
        sorted(vec![
            id(&world.ben),
            id(&world.cem),
            id(&world.dora),
            id(&world.eli)
        ]),
        "alle direkten Mitglieder des Vereins; die Chor-Mitgliedschaft allein zählt nicht"
    );
    assert!(!world.recipients(event).await.contains(&id(&world.outsider)));
}

#[sqlx::test]
async fn removing_oneself_notifies_the_others_but_not_the_actor(pool: PgPool) {
    let world = world(pool).await;
    world.remove(&world.eli, world.child, &world.eli).await;
    let event = world.last_event("team.member_removed").await;

    world.plan(event).await;

    assert_eq!(
        world.recipients(event).await,
        sorted(vec![id(&world.ada), id(&world.ben), id(&world.cem)])
    );
}

#[sqlx::test]
async fn leaving_goes_to_the_remaining_members(pool: PgPool) {
    let world = world(pool).await;
    world.leave(&world.eli, world.child).await;
    let event = world.last_event("team.member_left").await;

    let summary = world.plan(event).await;

    assert_eq!(summary["planned"], 3);
    assert_eq!(
        world.recipients(event).await,
        sorted(vec![id(&world.ada), id(&world.ben), id(&world.cem)])
    );
    let params = world.params(event).await;
    assert_eq!(
        (params["person"].clone(), params["team"].clone()),
        (json!("Eli"), json!("Chor"))
    );
    let again = world.plan(event).await;
    assert_eq!(
        (again["planned"].clone(), again["existing"].clone()),
        (json!(0), json!(3))
    );
}

#[sqlx::test]
async fn guests_are_never_recipients(pool: PgPool) {
    let world = world(pool).await;
    let link: Uuid = sqlx::query_scalar(
        "INSERT INTO invite_link (kind, team_id, token_hash, created_by, expires_at) \
         VALUES ('team', $1, sha256(gen_random_uuid()::text::bytea), $2, \
                 now() + interval '30 days') RETURNING id",
    )
    .bind(world.child)
    .bind(id(&world.ada))
    .fetch_one(&world.pool)
    .await
    .unwrap();
    let guest = world.frame.test_actor(ActorKind::Guest).await.unwrap();
    sqlx::query(
        "INSERT INTO guest (person_id, link_id, session_hash, return_hash) \
         VALUES ($1, $2, sha256(gen_random_uuid()::text::bytea), sha256(gen_random_uuid()::text::bytea))",
    )
    .bind(id(&guest))
    .bind(link)
    .execute(&world.pool)
    .await
    .unwrap();
    insert_membership(&world.pool, &guest, world.child).await;
    world.leave(&world.eli, world.child).await;
    let left = world.last_event("team.member_left").await;
    world.remove(&world.ada, world.child, &guest).await;
    let removed = world.last_event("team.member_removed").await;

    world.plan(left).await;
    world.plan(removed).await;

    assert!(!world.recipients(left).await.contains(&id(&guest)));
    assert_eq!(
        world.recipients(removed).await,
        sorted(vec![id(&world.ben), id(&world.cem)]),
        "der entfernte Gast bekommt nichts"
    );
}

#[sqlx::test]
async fn a_deleted_team_plans_nothing(pool: PgPool) {
    let world = world(pool).await;
    world.leave(&world.eli, world.child).await;
    let event = world.last_event("team.member_left").await;
    let mut connection = world.pool.acquire().await.unwrap();
    delete_team_tree(&mut connection, TeamId::new(world.child))
        .await
        .unwrap();

    let summary = world.plan(event).await;

    assert_eq!(
        summary,
        json!({ "planned": 0, "skipped": 0, "existing": 0 })
    );
}
