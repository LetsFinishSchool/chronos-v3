//! Operation `team.rename` (#94) über den Rahmen gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

// Bindet `chronos-domain` ein, damit `team.rename` im Verzeichnis der Operationen steht.
use chronos_core::{ActorKind, Environment, ErrorCode, Frame, Principal, Run};
use chronos_domain as _;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

struct Fixture {
    frame: Frame,
    team: Uuid,
    member: Principal,
}

async fn fixture(pool: &PgPool, name: &str) -> Fixture {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let member = frame.test_actor(ActorKind::Person).await.unwrap();
    let team = add_team(pool, name, &[&member]).await;
    Fixture {
        frame,
        team,
        member,
    }
}

async fn add_team(pool: &PgPool, name: &str, members: &[&Principal]) -> Uuid {
    let team: Uuid = sqlx::query_scalar("INSERT INTO team (name) VALUES ($1) RETURNING id")
        .bind(name)
        .fetch_one(pool)
        .await
        .unwrap();
    for member in members {
        sqlx::query("INSERT INTO membership (person_id, team_id) VALUES ($1, $2)")
            .bind(member.id().uuid())
            .bind(team)
            .execute(pool)
            .await
            .unwrap();
    }
    team
}

async fn rename(
    frame: &Frame,
    caller: &Principal,
    team: Uuid,
    name: &str,
    run: Run,
) -> Result<Value, Value> {
    frame
        .execute(
            caller,
            "team.rename",
            json!({ "team_id": team, "name": name }),
            Uuid::new_v4(),
            run,
        )
        .await
        .map(|outcome| outcome.result)
        .map_err(|error| serde_json::to_value(error).unwrap())
}

async fn team_name(pool: &PgPool, team: Uuid) -> String {
    sqlx::query_scalar("SELECT name FROM team WHERE id = $1")
        .bind(team)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Vorheriger Name je Ereignis in der Reihenfolge der Umbenennungen. Der Verlauf speichert
/// ihn nicht (K-004), das Ereignis trägt ihn.
async fn previous_names(pool: &PgPool) -> Vec<String> {
    sqlx::query_scalar("SELECT payload->>'previous_name' FROM outbox ORDER BY id")
        .fetch_all(pool)
        .await
        .unwrap()
}

async fn assert_no_history_or_events(pool: &PgPool) {
    for sql in [
        "SELECT count(*) FROM history",
        "SELECT count(*) FROM outbox",
    ] {
        let count: i64 = sqlx::query_scalar(sql).fetch_one(pool).await.unwrap();
        assert_eq!(count, 0, "{sql}");
    }
}

#[sqlx::test]
async fn member_renames_with_history_entry_and_an_event(pool: PgPool) {
    let Fixture {
        frame,
        team,
        member,
    } = fixture(&pool, "Jugendchor").await;
    let correlation_id = Uuid::new_v4();

    let outcome = frame
        .execute(
            &member,
            "team.rename",
            json!({ "team_id": team, "name": "  Kammerchor " }),
            correlation_id,
            Run::Apply,
        )
        .await
        .unwrap();

    assert!(outcome.applied);
    assert_eq!(outcome.result, json!({ "id": team, "name": "Kammerchor" }));
    assert_eq!(team_name(&pool, team).await, "Kammerchor");

    let history: (Uuid, String, String, Uuid, Uuid) =
        sqlx::query_as("SELECT actor, action, object_kind, object_id, correlation_id FROM history")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        history,
        (
            member.id().uuid(),
            "team.rename".to_owned(),
            "team".to_owned(),
            team,
            correlation_id,
        )
    );

    let event: (String, Value, Uuid, Uuid) =
        sqlx::query_as("SELECT event, payload, actor, correlation_id FROM outbox")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        event,
        (
            "team.renamed".to_owned(),
            json!({ "id": team, "name": "Kammerchor", "previous_name": "Jugendchor" }),
            member.id().uuid(),
            correlation_id,
        )
    );
}

#[sqlx::test]
async fn every_member_may_rename_not_only_the_first(pool: PgPool) {
    let Fixture {
        frame,
        team,
        member,
    } = fixture(&pool, "Jugendchor").await;
    let second = frame.test_actor(ActorKind::Person).await.unwrap();
    sqlx::query("INSERT INTO membership (person_id, team_id) VALUES ($1, $2)")
        .bind(second.id().uuid())
        .bind(team)
        .execute(&pool)
        .await
        .unwrap();

    rename(&frame, &second, team, "Kammerchor", Run::Apply)
        .await
        .unwrap();
    rename(&frame, &member, team, "Jugendchor 2", Run::Apply)
        .await
        .unwrap();

    assert_eq!(team_name(&pool, team).await, "Jugendchor 2");
    let previous = previous_names(&pool).await;
    assert_eq!(previous, ["Jugendchor", "Kammerchor"]);
}

#[sqlx::test]
async fn non_member_and_guest_are_refused_and_nothing_changes(pool: PgPool) {
    let Fixture { frame, team, .. } = fixture(&pool, "Jugendchor").await;
    let stranger = frame.test_actor(ActorKind::Person).await.unwrap();
    let guest = frame.test_actor(ActorKind::Guest).await.unwrap();
    // Auch ein Gast, der als Mitglied eingetragen ist, darf nicht umbenennen.
    sqlx::query("INSERT INTO membership (person_id, team_id) VALUES ($1, $2)")
        .bind(guest.id().uuid())
        .bind(team)
        .execute(&pool)
        .await
        .unwrap();

    // Mitgliedschaft in einem anderen Team gibt kein Recht an diesem.
    add_team(&pool, "Orchester", &[&stranger]).await;

    for caller in [&stranger, &guest] {
        let error = rename(&frame, caller, team, "Kammerchor", Run::Apply)
            .await
            .unwrap_err();
        assert_eq!(error["code"], ErrorCode::NotFound.as_str());
    }

    assert_eq!(team_name(&pool, team).await, "Jugendchor");
    assert_no_history_or_events(&pool).await;
}

async fn add_child_team(pool: &PgPool, name: &str, parent: Uuid, members: &[&Principal]) -> Uuid {
    let team: Uuid =
        sqlx::query_scalar("INSERT INTO team (name, parent_team_id) VALUES ($1, $2) RETURNING id")
            .bind(name)
            .bind(parent)
            .fetch_one(pool)
            .await
            .unwrap();
    for member in members {
        sqlx::query("INSERT INTO membership (person_id, team_id) VALUES ($1, $2)")
            .bind(member.id().uuid())
            .bind(team)
            .execute(pool)
            .await
            .unwrap();
    }
    team
}

#[sqlx::test]
async fn member_of_a_sub_team_renames_the_parent_team_with_history_entry(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let member = frame.test_actor(ActorKind::Person).await.unwrap();
    let club = add_team(&pool, "Verein", &[]).await;
    let choir = add_child_team(&pool, "Chor", club, &[]).await;
    add_child_team(&pool, "Sopran", choir, &[&member]).await;
    let correlation_id = Uuid::new_v4();

    let outcome = frame
        .execute(
            &member,
            "team.rename",
            json!({ "team_id": club, "name": "Kulturverein" }),
            correlation_id,
            Run::Apply,
        )
        .await
        .unwrap();

    assert_eq!(
        outcome.result,
        json!({ "id": club, "name": "Kulturverein" })
    );
    assert_eq!(team_name(&pool, club).await, "Kulturverein");
    let history: (Uuid, String, Uuid, Uuid) =
        sqlx::query_as("SELECT actor, action, object_id, correlation_id FROM history")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        history,
        (
            member.id().uuid(),
            "team.rename".to_owned(),
            club,
            correlation_id
        )
    );
    assert_eq!(previous_names(&pool).await, ["Verein"]);
}

#[sqlx::test]
async fn membership_in_a_sibling_or_a_parent_gives_no_right_on_the_other_branch(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let member = frame.test_actor(ActorKind::Person).await.unwrap();
    let club = add_team(&pool, "Verein", &[]).await;
    let choir = add_child_team(&pool, "Chor", club, &[&member]).await;
    let sibling = add_child_team(&pool, "Orchester", club, &[]).await;
    let child = add_child_team(&pool, "Sopran", choir, &[]).await;

    // Mitglied von Chor (und damit Verein), aber nicht des Geschwisters und nicht des Kindes.
    for team in [sibling, child] {
        let error = rename(&frame, &member, team, "Neu", Run::Apply)
            .await
            .unwrap_err();
        assert_eq!(error["code"], ErrorCode::NotFound.as_str());
    }
    rename(&frame, &member, club, "Neu", Run::Apply)
        .await
        .unwrap();

    assert_eq!(team_name(&pool, sibling).await, "Orchester");
    assert_eq!(team_name(&pool, child).await, "Sopran");
}

#[sqlx::test]
async fn guest_in_a_sub_team_is_refused_for_the_parent_team_and_for_its_own(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let guest = frame.test_actor(ActorKind::Guest).await.unwrap();
    let club = add_team(&pool, "Verein", &[]).await;
    let choir = add_child_team(&pool, "Chor", club, &[&guest]).await;

    for team in [club, choir] {
        let error = rename(&frame, &guest, team, "Neu", Run::Apply)
            .await
            .unwrap_err();
        assert_eq!(error["code"], ErrorCode::NotFound.as_str());
    }

    assert_eq!(team_name(&pool, club).await, "Verein");
    assert_eq!(team_name(&pool, choir).await, "Chor");
    assert_no_history_or_events(&pool).await;
}

#[sqlx::test]
async fn unknown_team_looks_exactly_like_a_team_of_others(pool: PgPool) {
    let Fixture { frame, team, .. } = fixture(&pool, "Jugendchor").await;
    let stranger = frame.test_actor(ActorKind::Person).await.unwrap();

    let foreign = rename(&frame, &stranger, team, "Kammerchor", Run::Apply)
        .await
        .unwrap_err();
    let unknown = rename(&frame, &stranger, Uuid::new_v4(), "Kammerchor", Run::Apply)
        .await
        .unwrap_err();

    assert_eq!(foreign["code"], ErrorCode::NotFound.as_str());
    assert_eq!(unknown, foreign);
    assert_no_history_or_events(&pool).await;
}

#[sqlx::test]
async fn concurrent_renames_report_a_consistent_chain_of_previous_names(pool: PgPool) {
    let Fixture {
        frame,
        team,
        member,
    } = fixture(&pool, "Jugendchor").await;

    let (first, second) = tokio::join!(
        rename(&frame, &member, team, "Kammerchor", Run::Apply),
        rename(&frame, &member, team, "Kinderchor", Run::Apply),
    );
    first.unwrap();
    second.unwrap();

    let previous = previous_names(&pool).await;
    // Ohne Sperre lesen beide den Ausgangsnamen; mit Sperre baut das zweite Ereignis auf
    // dem Ergebnis des ersten auf.
    let final_name = team_name(&pool, team).await;
    let loser = if final_name == "Kammerchor" {
        "Kinderchor"
    } else {
        "Kammerchor"
    };
    assert_eq!(previous, ["Jugendchor", loser]);
}

#[sqlx::test]
async fn invalid_names_fail_like_team_create_and_keep_the_old_name(pool: PgPool) {
    let Fixture {
        frame,
        team,
        member,
    } = fixture(&pool, "Jugendchor").await;
    let cases = [
        ("", "empty"),
        ("   \t ", "empty"),
        (&"a".repeat(33), "too_long"),
        (&"ä".repeat(33), "too_long"),
        (&"😀".repeat(33), "too_long"),
    ];

    for (name, reason) in cases {
        let error = rename(&frame, &member, team, name, Run::Apply)
            .await
            .unwrap_err();
        assert_eq!(
            error["code"],
            ErrorCode::ValidationError.as_str(),
            "name {name:?}"
        );
        assert_eq!(error["params"]["field"], "name", "name {name:?}");
        assert_eq!(error["params"]["reason"], reason, "name {name:?}");
    }
    assert_eq!(team_name(&pool, team).await, "Jugendchor");
    assert_no_history_or_events(&pool).await;
}

#[sqlx::test]
async fn names_of_exactly_32_characters_are_accepted_even_if_multibyte(pool: PgPool) {
    let Fixture {
        frame,
        team,
        member,
    } = fixture(&pool, "Jugendchor").await;

    for name in ["a".repeat(32), "ä".repeat(32), "😀".repeat(32)] {
        let result = rename(&frame, &member, team, &name, Run::Apply)
            .await
            .unwrap();
        assert_eq!(result["name"], name.as_str());
        assert_eq!(team_name(&pool, team).await, name);
    }
}

#[sqlx::test]
async fn non_member_sees_not_found_even_for_an_invalid_name(pool: PgPool) {
    let Fixture { frame, team, .. } = fixture(&pool, "Jugendchor").await;
    let stranger = frame.test_actor(ActorKind::Person).await.unwrap();

    let error = rename(&frame, &stranger, team, "", Run::Apply)
        .await
        .unwrap_err();

    assert_eq!(error["code"], ErrorCode::NotFound.as_str());
}

#[sqlx::test]
async fn renaming_to_the_same_name_writes_neither_history_nor_event(pool: PgPool) {
    let Fixture {
        frame,
        team,
        member,
    } = fixture(&pool, "Jugendchor").await;

    for name in ["Jugendchor", "  Jugendchor\t"] {
        let result = rename(&frame, &member, team, name, Run::Apply)
            .await
            .unwrap();
        assert_eq!(result, json!({ "id": team, "name": "Jugendchor" }));
    }

    assert_eq!(team_name(&pool, team).await, "Jugendchor");
    assert_no_history_or_events(&pool).await;
}

#[sqlx::test]
async fn a_name_differing_only_in_case_is_a_rename(pool: PgPool) {
    let Fixture {
        frame,
        team,
        member,
    } = fixture(&pool, "Jugendchor").await;

    rename(&frame, &member, team, "jugendchor", Run::Apply)
        .await
        .unwrap();

    assert_eq!(team_name(&pool, team).await, "jugendchor");
    let events: i64 = sqlx::query_scalar("SELECT count(*) FROM outbox")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(events, 1);
}

#[sqlx::test]
async fn dry_run_previews_the_change_without_writing(pool: PgPool) {
    let Fixture {
        frame,
        team,
        member,
    } = fixture(&pool, "Jugendchor").await;

    let outcome = frame
        .execute(
            &member,
            "team.rename",
            json!({ "team_id": team, "name": "Kammerchor" }),
            Uuid::new_v4(),
            Run::DryRun,
        )
        .await
        .unwrap();

    assert!(!outcome.applied);
    assert_eq!(outcome.result["name"], "Kammerchor");
    assert_eq!(outcome.changes.len(), 1);
    assert_eq!(outcome.events.len(), 1);
    assert_eq!(team_name(&pool, team).await, "Jugendchor");
    assert_no_history_or_events(&pool).await;
}

#[sqlx::test]
async fn only_the_named_team_is_renamed(pool: PgPool) {
    let Fixture {
        frame,
        team,
        member,
    } = fixture(&pool, "Jugendchor").await;
    let other = add_team(&pool, "Orchester", &[&member]).await;

    rename(&frame, &member, team, "Kammerchor", Run::Apply)
        .await
        .unwrap();

    assert_eq!(team_name(&pool, other).await, "Orchester");
}

#[test]
fn operation_schema_snapshot() {
    let operations = Frame::describe();
    let rename = operations
        .as_array()
        .unwrap()
        .iter()
        .find(|operation| operation["name"] == "team.rename")
        .unwrap();
    insta::assert_json_snapshot!(rename);
}
