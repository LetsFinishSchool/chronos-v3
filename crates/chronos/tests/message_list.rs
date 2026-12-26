//! Operation `message.list` (#422) über den Rahmen gegen echtes PostgreSQL. Voraussetzung:
//! `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use chronos_core::time::Timestamp;
use chronos_core::{ActorKind, Environment, Error, ErrorCode, Frame, Principal, Run};
use chronos_domain::appointments::{AppointmentKind, NewAppointment, insert_appointment};
use chronos_domain::teams::{self, TeamId};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

const HOUR: i64 = 3600;

async fn new_team(pool: &PgPool, name: &str, parent: Option<Uuid>) -> Uuid {
    sqlx::query_scalar("INSERT INTO team (name, parent_team_id) VALUES ($1, $2) RETURNING id")
        .bind(name)
        .bind(parent)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Ein Gast zählt nur als Mitglied, solange sein Link gilt (#447): Er bekommt den Team-Link,
/// über den er beigetreten wäre, und eine Gast-Sitzung dazu.
async fn bind_guest_to_valid_link(pool: &PgPool, team: Uuid, guest: &Principal) {
    let creator: Uuid =
        sqlx::query_scalar("INSERT INTO person (kind) VALUES ('person') RETURNING id")
            .fetch_one(pool)
            .await
            .unwrap();
    let link: Uuid = sqlx::query_scalar(
        "INSERT INTO invite_link (kind, team_id, token_hash, created_by, expires_at) \
         VALUES ('team', $1, sha256(gen_random_uuid()::text::bytea), $2, \
                 now() + interval '30 days') RETURNING id",
    )
    .bind(team)
    .bind(creator)
    .fetch_one(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO guest (person_id, link_id, session_hash, return_hash) \
         VALUES ($1, $2, sha256(gen_random_uuid()::text::bytea), \
                 sha256(gen_random_uuid()::text::bytea))",
    )
    .bind(guest.id().uuid())
    .bind(link)
    .execute(pool)
    .await
    .unwrap();
}

async fn join(pool: &PgPool, team: Uuid, member: &Principal) {
    if member.kind() == chronos_core::ActorKind::Guest {
        bind_guest_to_valid_link(pool, team, member).await;
    }
    teams::add_member(
        &mut pool.acquire().await.unwrap(),
        TeamId::new(team),
        member.id(),
    )
    .await
    .unwrap();
}

async fn meeting(pool: &PgPool, team: Uuid) -> Uuid {
    let starts_at = Timestamp::from_second(Timestamp::now().as_second() + HOUR).unwrap();
    let new = NewAppointment {
        team_id: TeamId::new(team),
        kind: AppointmentKind::Meeting,
        title: "Probe".to_owned(),
        description: String::new(),
        location: String::new(),
        starts_at,
        ends_at: Some(Timestamp::from_second(starts_at.as_second() + HOUR).unwrap()),
        time_zone: "Europe/Berlin".to_owned(),
    };
    let mut conn = pool.acquire().await.unwrap();
    insert_appointment(&mut conn, &new).await.unwrap().id.uuid()
}

async fn set_name(pool: &PgPool, person: &Principal, name: Option<&str>) {
    sqlx::query("UPDATE person SET display_name = $2 WHERE id = $1")
        .bind(person.id().uuid())
        .bind(name)
        .execute(pool)
        .await
        .unwrap();
}

/// Nutzernachricht zur Sekunde `second` (feste Zeit, damit die Reihenfolge nicht vom Takt
/// abhängt).
async fn say(
    pool: &PgPool,
    appointment: Uuid,
    author: &Principal,
    body: &str,
    second: i64,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO message (appointment_id, author_id, kind, body, created_at) \
         VALUES ($1, $2, 'user', $3, to_timestamp($4)) RETURNING id",
    )
    .bind(appointment)
    .bind(author.id().uuid())
    .bind(body)
    .bind(1_800_000_000 + second)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn list(
    frame: &Frame,
    caller: &Principal,
    appointment: Uuid,
    extra: Value,
) -> Result<Value, Error> {
    let mut params = json!({ "appointment_id": appointment });
    params
        .as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    frame
        .execute(caller, "message.list", params, Uuid::new_v4(), Run::Apply)
        .await
        .map(|outcome| outcome.result)
}

fn bodies(page: &Value) -> Vec<&str> {
    page["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|message| message["body"].as_str().unwrap())
        .collect()
}

#[sqlx::test]
async fn messages_come_in_ascending_order_with_author_and_mine(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let team = new_team(&pool, "Chor", None).await;
    let appointment = meeting(&pool, team).await;
    let me = frame.test_actor(ActorKind::Person).await.unwrap();
    let anna = frame.test_actor(ActorKind::Person).await.unwrap();
    for person in [&me, &anna] {
        join(&pool, team, person).await;
    }
    set_name(&pool, &anna, Some("Anna")).await;
    let id = say(&pool, appointment, &anna, "zweite", 20).await;
    say(&pool, appointment, &me, "dritte", 30).await;
    say(&pool, appointment, &anna, "erste", 10).await;

    let page = list(&frame, &me, appointment, json!({})).await.unwrap();
    assert_eq!(bodies(&page), ["erste", "zweite", "dritte"]);
    assert_eq!(page["has_older"], false);
    assert_eq!(page["older"], Value::Null);
    let second = &page["messages"][1];
    assert_eq!(second["id"], id.to_string());
    assert_eq!(second["kind"], "user");
    assert_eq!(second["author"]["id"], anna.id().uuid().to_string());
    assert_eq!(second["author"]["display_name"], "Anna");
    assert_eq!(second["params"], Value::Null);
    assert_eq!(second["deleted"], false);
    assert_eq!(second["mine"], false);
    assert_eq!(second["created_at"], "2027-01-15T08:00:20Z");
    assert_eq!(page["messages"][2]["mine"], true);
    assert_eq!(page["messages"][0]["mine"], false);
}

#[sqlx::test]
async fn reported_by_me_is_true_only_for_the_reporter(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let team = new_team(&pool, "Chor", None).await;
    let appointment = meeting(&pool, team).await;
    let me = frame.test_actor(ActorKind::Person).await.unwrap();
    let anna = frame.test_actor(ActorKind::Person).await.unwrap();
    for person in [&me, &anna] {
        join(&pool, team, person).await;
    }
    let reported = say(&pool, appointment, &anna, "gemeldet", 10).await;
    say(&pool, appointment, &anna, "nicht gemeldet", 20).await;
    let own = say(&pool, appointment, &me, "meine", 30).await;
    sqlx::query(
        "INSERT INTO message_report (message_id, reporter_id, reason, body_copy) \
         VALUES ($1, $2, 'Grund', 'gemeldet')",
    )
    .bind(reported)
    .bind(me.id().uuid())
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO message_report (message_id, reporter_id, reason, body_copy) \
         VALUES ($1, $2, 'Grund', 'meine')",
    )
    .bind(own)
    .bind(anna.id().uuid())
    .execute(&pool)
    .await
    .unwrap();

    let seen_by_me = list(&frame, &me, appointment, json!({})).await.unwrap();
    let flags: Vec<(&str, bool)> = seen_by_me["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| {
            (
                m["body"].as_str().unwrap(),
                m["reported_by_me"].as_bool().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        flags,
        [
            ("gemeldet", true),
            ("nicht gemeldet", false),
            ("meine", false)
        ]
    );
    let seen_by_anna = list(&frame, &anna, appointment, json!({})).await.unwrap();
    let flags: Vec<bool> = seen_by_anna["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["reported_by_me"].as_bool().unwrap())
        .collect();
    assert_eq!(flags, [false, false, true]);
}

#[sqlx::test]
async fn author_without_display_name_is_null(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let team = new_team(&pool, "Chor", None).await;
    let appointment = meeting(&pool, team).await;
    let me = frame.test_actor(ActorKind::Person).await.unwrap();
    join(&pool, team, &me).await;
    set_name(&pool, &me, None).await;
    say(&pool, appointment, &me, "hallo", 1).await;

    let page = list(&frame, &me, appointment, json!({})).await.unwrap();
    let author = &page["messages"][0]["author"];
    assert_eq!(author["id"], me.id().uuid().to_string());
    assert!(author["display_name"].is_null());
    assert!(author.as_object().unwrap().contains_key("display_name"));
    assert_eq!(page["messages"][0]["mine"], true);
}

#[sqlx::test]
async fn deleted_message_is_a_placeholder_and_system_message_has_params(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let team = new_team(&pool, "Chor", None).await;
    let appointment = meeting(&pool, team).await;
    let me = frame.test_actor(ActorKind::Person).await.unwrap();
    join(&pool, team, &me).await;
    let rule = frame.test_actor(ActorKind::Rule).await.unwrap();
    let deleted = say(&pool, appointment, &me, "weg", 10).await;
    sqlx::query("UPDATE message SET body = NULL, deleted_at = now() WHERE id = $1")
        .bind(deleted)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO message (appointment_id, author_id, kind, params, event_id, created_at) \
         VALUES ($1, $2, 'system', '{\"template\":\"cancelled\"}', 1, to_timestamp($3))",
    )
    .bind(appointment)
    .bind(rule.id().uuid())
    .bind(1_800_000_020_i64)
    .execute(&pool)
    .await
    .unwrap();

    let page = list(&frame, &me, appointment, json!({})).await.unwrap();
    let messages = page["messages"].as_array().unwrap();
    assert_eq!(messages.len(), 2);
    let placeholder = &messages[0];
    assert_eq!(placeholder["deleted"], true);
    assert_eq!(placeholder["kind"], "user");
    assert!(placeholder["body"].is_null());
    assert_eq!(placeholder["mine"], true);
    assert_eq!(placeholder["author"]["id"], me.id().uuid().to_string());
    let system = &messages[1];
    assert_eq!(system["kind"], "system");
    assert!(system["author"].is_null());
    assert!(system["body"].is_null());
    assert_eq!(system["params"], json!({ "template": "cancelled" }));
    assert_eq!(system["deleted"], false);
    assert_eq!(system["mine"], false);
}

#[sqlx::test]
async fn pages_follow_with_before_at_the_boundaries(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let team = new_team(&pool, "Chor", None).await;
    let appointment = meeting(&pool, team).await;
    let me = frame.test_actor(ActorKind::Person).await.unwrap();
    join(&pool, team, &me).await;
    for n in 1..=5 {
        // Zwei Nachrichten teilen sich die Zeit; die Kennung entscheidet.
        say(&pool, appointment, &me, &format!("m{n}"), n.min(4)).await;
    }

    let all = list(&frame, &me, appointment, json!({ "limit": 5 }))
        .await
        .unwrap();
    assert_eq!(all["messages"].as_array().unwrap().len(), 5);
    assert_eq!(all["has_older"], false);
    assert_eq!(all["older"], Value::Null);

    let newest = list(&frame, &me, appointment, json!({ "limit": 4 }))
        .await
        .unwrap();
    assert_eq!(newest["messages"].as_array().unwrap().len(), 4);
    assert_eq!(newest["has_older"], true);
    let older = newest["older"].as_str().unwrap();

    let rest = list(
        &frame,
        &me,
        appointment,
        json!({ "limit": 4, "before": older }),
    )
    .await
    .unwrap();
    assert_eq!(rest["messages"].as_array().unwrap().len(), 1);
    assert_eq!(rest["has_older"], false);
    assert_eq!(rest["older"], Value::Null);

    let mut seen: Vec<String> = bodies(&rest).into_iter().map(str::to_owned).collect();
    seen.extend(bodies(&newest).into_iter().map(str::to_owned));
    let mut expected: Vec<String> = all["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|message| message["body"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(seen.len(), 5);
    expected.sort();
    seen.sort();
    assert_eq!(seen, expected, "no message twice, none missing");

    let mut cursor: Option<String> = None;
    let mut collected: Vec<Vec<String>> = Vec::new();
    loop {
        let extra = match &cursor {
            Some(cursor) => json!({ "limit": 2, "before": cursor }),
            None => json!({ "limit": 2 }),
        };
        let page = list(&frame, &me, appointment, extra).await.unwrap();
        collected.push(bodies(&page).into_iter().map(str::to_owned).collect());
        match page["older"].as_str() {
            Some(older) => cursor = Some(older.to_owned()),
            None => break,
        }
    }
    assert_eq!(
        collected.iter().map(Vec::len).collect::<Vec<_>>(),
        [2, 2, 1]
    );
    let flat: Vec<String> = collected.into_iter().rev().flatten().collect();
    let in_order: Vec<String> = all["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|message| message["body"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(flat, in_order);
}

#[sqlx::test]
async fn default_and_maximum_limit(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let team = new_team(&pool, "Chor", None).await;
    let appointment = meeting(&pool, team).await;
    let me = frame.test_actor(ActorKind::Person).await.unwrap();
    join(&pool, team, &me).await;
    sqlx::query(
        "INSERT INTO message (appointment_id, author_id, kind, body, created_at) \
         SELECT $1, $2, 'user', 'm' || n, to_timestamp(1800000000 + n) FROM generate_series(1, 120) n",
    )
    .bind(appointment)
    .bind(me.id().uuid())
    .execute(&pool)
    .await
    .unwrap();

    let page = list(&frame, &me, appointment, json!({})).await.unwrap();
    assert_eq!(page["messages"].as_array().unwrap().len(), 50);
    assert_eq!(page["has_older"], true);
    assert_eq!(page["messages"][49]["body"], "m120");
    let page = list(&frame, &me, appointment, json!({ "limit": 100 }))
        .await
        .unwrap();
    assert_eq!(page["messages"].as_array().unwrap().len(), 100);
    for limit in [0, 101] {
        let error = list(&frame, &me, appointment, json!({ "limit": limit }))
            .await
            .unwrap_err();
        assert_eq!(error.code, ErrorCode::ValidationError, "{limit}");
        assert_eq!(error.params["field"], "limit");
    }
    let error = list(&frame, &me, appointment, json!({ "before": "kaputt!" }))
        .await
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::ValidationError);
    assert_eq!(error.params["field"], "before");
}

#[sqlx::test]
async fn member_of_only_a_sub_team_does_not_see_the_messages_of_the_parent_team(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let parent = new_team(&pool, "Chor", None).await;
    let child = new_team(&pool, "Alt", Some(parent)).await;
    let appointment = meeting(&pool, parent).await;
    let member = frame.test_actor(ActorKind::Person).await.unwrap();
    join(&pool, child, &member).await;
    say(&pool, appointment, &member, "hallo", 1).await;

    let error = list(&frame, &member, appointment, json!({}))
        .await
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::NotFound);
}

#[sqlx::test]
async fn everyone_else_gets_the_same_not_found(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let parent = new_team(&pool, "Chor", None).await;
    let child = new_team(&pool, "Alt", Some(parent)).await;
    let sibling = new_team(&pool, "Jung", Some(parent)).await;
    let other = new_team(&pool, "Fremd", None).await;
    let appointment = meeting(&pool, child).await;
    let gone = meeting(&pool, child).await;
    let in_deleted_team = {
        let team = new_team(&pool, "Weg", None).await;
        let id = meeting(&pool, team).await;
        sqlx::query("UPDATE team SET deleted_at = now(), deletion_group_id = gen_random_uuid() WHERE id = $1")
            .bind(team)
            .execute(&pool)
            .await
            .unwrap();
        id
    };
    sqlx::query("UPDATE appointment SET deleted_at = now(), deletion_group_id = gen_random_uuid() WHERE id = $1")
        .bind(gone)
        .execute(&pool)
        .await
        .unwrap();
    let author = frame.test_actor(ActorKind::Person).await.unwrap();
    join(&pool, child, &author).await;
    say(&pool, appointment, &author, "geheim", 1).await;
    say(&pool, gone, &author, "geheim", 1).await;

    let outsider = frame.test_actor(ActorKind::Person).await.unwrap();
    let sibling_member = frame.test_actor(ActorKind::Person).await.unwrap();
    join(&pool, sibling, &sibling_member).await;
    let guest_elsewhere = frame.test_actor(ActorKind::Guest).await.unwrap();
    join(&pool, other, &guest_elsewhere).await;
    let parent_member = frame.test_actor(ActorKind::Person).await.unwrap();
    join(&pool, parent, &parent_member).await;

    let mut answers = Vec::new();
    for (caller, target) in [
        (&outsider, appointment),
        (&sibling_member, appointment),
        (&guest_elsewhere, appointment),
        (&parent_member, appointment),
        (&author, Uuid::new_v4()),
        (&author, gone),
        (&author, in_deleted_team),
    ] {
        answers.push(list(&frame, caller, target, json!({})).await.unwrap_err());
    }
    // Berechtigung vor der Prüfung der übrigen Parameter.
    answers.push(
        list(
            &frame,
            &outsider,
            appointment,
            json!({ "limit": 0, "before": "x" }),
        )
        .await
        .unwrap_err(),
    );
    assert!(answers.iter().all(|error| *error == Error::not_found()));
    assert!(
        answers.iter().all(|error| error.params.is_empty()),
        "no parameter tells the cases apart"
    );
}

#[sqlx::test]
async fn guest_of_the_team_gets_not_found_until_messages_open_for_guests(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let team = new_team(&pool, "Chor", None).await;
    let appointment = meeting(&pool, team).await;
    let guest = frame.test_actor(ActorKind::Guest).await.unwrap();
    join(&pool, team, &guest).await;
    let member = frame.test_actor(ActorKind::Person).await.unwrap();
    join(&pool, team, &member).await;
    say(&pool, appointment, &member, "hallo", 1).await;

    // Nachrichten für Gäste gehören zu F-010 (#449 hält sie bis dahin aus der Positivliste).
    let error = list(&frame, &guest, appointment, json!({}))
        .await
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::NotFound);
}

#[sqlx::test]
async fn reading_writes_neither_history_nor_outbox(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let team = new_team(&pool, "Chor", None).await;
    let appointment = meeting(&pool, team).await;
    let me = frame.test_actor(ActorKind::Person).await.unwrap();
    join(&pool, team, &me).await;
    say(&pool, appointment, &me, "hallo", 1).await;

    let outcome = frame
        .execute(
            &me,
            "message.list",
            json!({ "appointment_id": appointment }),
            Uuid::new_v4(),
            Run::Apply,
        )
        .await
        .unwrap();
    assert!(outcome.changes.is_empty());
    assert!(outcome.events.is_empty());
    let counts: (i64, i64) =
        sqlx::query_as("SELECT (SELECT count(*) FROM history), (SELECT count(*) FROM outbox)")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(counts, (0, 0));
}

#[test]
fn operation_schema_snapshot() {
    let operations = Frame::describe();
    let operation = operations
        .as_array()
        .unwrap()
        .iter()
        .find(|operation| operation["name"] == "message.list")
        .unwrap();
    insta::assert_json_snapshot!("message_list", operation);
}
