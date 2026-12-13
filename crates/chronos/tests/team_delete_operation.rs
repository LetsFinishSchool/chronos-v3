//! Operation `team.delete` (#195) über den Rahmen gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

// Bindet `chronos-domain` ein, damit `team.delete` im Verzeichnis der Operationen steht.
use std::time::Duration;

use chronos_core::{ActorKind, Environment, ErrorCode, Frame, Principal, Run};
use chronos_domain as _;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

async fn add_team(pool: &PgPool, name: &str, parent: Option<Uuid>, members: &[&Principal]) -> Uuid {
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

async fn execute(
    frame: &Frame,
    caller: &Principal,
    name: &str,
    params: Value,
    run: Run,
) -> Result<Value, Value> {
    frame
        .execute(caller, name, params, Uuid::new_v4(), run)
        .await
        .map(|outcome| outcome.result)
        .map_err(|error| serde_json::to_value(error).unwrap())
}

async fn delete(frame: &Frame, caller: &Principal, team: Uuid, run: Run) -> Result<Value, Value> {
    execute(
        frame,
        caller,
        "team.delete",
        json!({ "team_id": team }),
        run,
    )
    .await
}

/// Teams ohne Löschzustand, nach Name.
async fn live_team_names(pool: &PgPool) -> Vec<String> {
    sqlx::query_scalar("SELECT name FROM team WHERE deleted_at IS NULL ORDER BY name")
        .fetch_all(pool)
        .await
        .unwrap()
}

async fn assert_no_history_or_events(pool: &PgPool) {
    let history: i64 = sqlx::query_scalar("SELECT count(*) FROM history")
        .fetch_one(pool)
        .await
        .unwrap();
    let events: i64 = sqlx::query_scalar("SELECT count(*) FROM outbox")
        .fetch_one(pool)
        .await
        .unwrap();
    assert_eq!((history, events), (0, 0));
}

async fn assert_nothing_written(pool: &PgPool) {
    assert_no_history_or_events(pool).await;
    let deleted: i64 = sqlx::query_scalar("SELECT count(*) FROM team WHERE deleted_at IS NOT NULL")
        .fetch_one(pool)
        .await
        .unwrap();
    assert_eq!(deleted, 0);
}

#[sqlx::test]
async fn member_deletes_a_root_with_two_levels_below_it(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let member = frame.test_actor(ActorKind::Person).await.unwrap();
    let root = add_team(&pool, "Verein", None, &[&member]).await;
    let child = add_team(&pool, "Chor", Some(root), &[]).await;
    let grandchild = add_team(&pool, "Sopran", Some(child), &[]).await;
    let other = add_team(&pool, "Band", None, &[&member]).await;
    let correlation_id = Uuid::new_v4();

    let outcome = frame
        .execute(
            &member,
            "team.delete",
            json!({ "team_id": root }),
            correlation_id,
            Run::Apply,
        )
        .await
        .unwrap();

    assert!(outcome.applied);
    assert_eq!(outcome.result, json!({ "id": root, "deleted_teams": 3 }));
    assert_eq!(live_team_names(&pool).await, ["Band"]);
    let listed = execute(&frame, &member, "team.list", json!({}), Run::Apply)
        .await
        .unwrap();
    assert_eq!(
        listed,
        json!({ "teams": [{
            "id": other, "name": "Band", "parent_team_id": null, "member": true
        }] })
    );
    for team in [root, child, grandchild] {
        let error = execute(
            &frame,
            &member,
            "team.rename",
            json!({ "team_id": team, "name": "Neu" }),
            Run::Apply,
        )
        .await
        .unwrap_err();
        assert_eq!(error["code"], ErrorCode::NotFound.as_str());
    }

    let groups: Vec<(Uuid, Uuid)> = sqlx::query_as(
        "SELECT id, deletion_group_id FROM team WHERE deleted_at IS NOT NULL ORDER BY name",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(groups.len(), 3);
    let group = groups[0].1;
    assert!(groups.iter().all(|(_, other)| *other == group));
    let one_deletion_time: i64 = sqlx::query_scalar(
        "SELECT count(DISTINCT deleted_at) FROM team WHERE deleted_at IS NOT NULL",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(one_deletion_time, 1);

    let history: Vec<(Uuid, String, String, Uuid, Uuid, bool)> = sqlx::query_as(
        "SELECT actor, action, object_kind, object_id, correlation_id, occurred_at IS NOT NULL \
         FROM history WHERE action = 'team.delete' ORDER BY object_id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    let mut expected: Vec<_> = [root, child, grandchild]
        .into_iter()
        .map(|team| {
            (
                member.id().uuid(),
                "team.delete".to_owned(),
                "team".to_owned(),
                team,
                correlation_id,
                true,
            )
        })
        .collect();
    expected.sort_by_key(|row| row.3);
    assert_eq!(history, expected);

    let events: Vec<(String, Value, Uuid, Uuid)> = sqlx::query_as(
        "SELECT event, payload, actor, correlation_id FROM outbox WHERE event = 'team.deleted'",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(events.len(), 1);
    let (name, payload, actor, event_correlation) = &events[0];
    assert_eq!(name, "team.deleted");
    assert_eq!(*actor, member.id().uuid());
    assert_eq!(*event_correlation, correlation_id);
    assert_eq!(payload["id"], json!(root));
    assert_eq!(payload["name"], "Verein");
    assert_eq!(payload["deletion_group_id"], json!(group));
    assert_eq!(
        payload["team_ids"],
        json!([root, child, grandchild]),
        "the team itself first, then level by level"
    );
}

#[sqlx::test]
async fn deleting_a_sub_team_leaves_parent_and_siblings_alive(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let member = frame.test_actor(ActorKind::Person).await.unwrap();
    let root = add_team(&pool, "Verein", None, &[&member]).await;
    let child = add_team(&pool, "Chor", Some(root), &[&member]).await;
    add_team(&pool, "Alt", Some(root), &[]).await;
    add_team(&pool, "Sopran", Some(child), &[]).await;

    let result = delete(&frame, &member, child, Run::Apply).await.unwrap();

    assert_eq!(result, json!({ "id": child, "deleted_teams": 2 }));
    assert_eq!(live_team_names(&pool).await, ["Alt", "Verein"]);
}

#[sqlx::test]
async fn member_of_only_a_sub_team_deletes_the_parent_team(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let deep_member = frame.test_actor(ActorKind::Person).await.unwrap();
    let root = add_team(&pool, "Verein", None, &[]).await;
    let child = add_team(&pool, "Chor", Some(root), &[]).await;
    add_team(&pool, "Sopran", Some(child), &[&deep_member]).await;

    let result = delete(&frame, &deep_member, root, Run::Apply)
        .await
        .unwrap();

    assert_eq!(result, json!({ "id": root, "deleted_teams": 3 }));
    assert!(live_team_names(&pool).await.is_empty());
}

#[sqlx::test]
async fn membership_in_the_parent_gives_no_right_on_a_sub_team(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let parent_member = frame.test_actor(ActorKind::Person).await.unwrap();
    let root = add_team(&pool, "Verein", None, &[&parent_member]).await;
    let child = add_team(&pool, "Chor", Some(root), &[]).await;

    let error = delete(&frame, &parent_member, child, Run::Apply)
        .await
        .unwrap_err();

    assert_eq!(error["code"], ErrorCode::NotFound.as_str());
    assert_nothing_written(&pool).await;
}

#[sqlx::test]
async fn non_member_unknown_and_already_deleted_look_the_same_and_change_nothing(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let member = frame.test_actor(ActorKind::Person).await.unwrap();
    let outsider = frame.test_actor(ActorKind::Person).await.unwrap();
    let team = add_team(&pool, "Chor", None, &[&member]).await;
    let gone = add_team(&pool, "Weg", None, &[&member]).await;
    sqlx::query(
        "UPDATE team SET deleted_at = now(), deletion_group_id = gen_random_uuid() WHERE id = $1",
    )
    .bind(gone)
    .execute(&pool)
    .await
    .unwrap();
    let deleted_before: (Option<Uuid>, Option<String>) =
        sqlx::query_as("SELECT deletion_group_id, deleted_at::text FROM team WHERE id = $1")
            .bind(gone)
            .fetch_one(&pool)
            .await
            .unwrap();
    let cases = [
        ("non-member", &outsider, team),
        ("unknown", &member, Uuid::new_v4()),
        ("already deleted", &member, gone),
    ];

    for (case, caller, target) in cases {
        let error = delete(&frame, caller, target, Run::Apply)
            .await
            .unwrap_err();
        assert_eq!(error["code"], ErrorCode::NotFound.as_str(), "{case}");
        assert_eq!(error["params"], json!({}), "{case}");
    }

    assert_eq!(live_team_names(&pool).await, ["Chor"]);
    let deleted_after: (Option<Uuid>, Option<String>) =
        sqlx::query_as("SELECT deletion_group_id, deleted_at::text FROM team WHERE id = $1")
            .bind(gone)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(deleted_after, deleted_before);
    assert_no_history_or_events(&pool).await;
}

#[sqlx::test]
async fn guest_is_refused_even_with_a_membership_row(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let guest = frame.test_actor(ActorKind::Guest).await.unwrap();
    let team = add_team(&pool, "Chor", None, &[&guest]).await;

    let error = delete(&frame, &guest, team, Run::Apply).await.unwrap_err();

    assert_eq!(error["code"], ErrorCode::NotFound.as_str());
    assert_nothing_written(&pool).await;
    assert_eq!(live_team_names(&pool).await, ["Chor"]);
}

#[sqlx::test]
async fn dry_run_rolls_back_and_shows_the_same_errors(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let member = frame.test_actor(ActorKind::Person).await.unwrap();
    let outsider = frame.test_actor(ActorKind::Person).await.unwrap();
    let root = add_team(&pool, "Verein", None, &[&member]).await;
    let child = add_team(&pool, "Chor", Some(root), &[]).await;

    let outcome = frame
        .execute(
            &member,
            "team.delete",
            json!({ "team_id": root }),
            Uuid::new_v4(),
            Run::DryRun,
        )
        .await
        .unwrap();

    assert!(!outcome.applied);
    assert_eq!(outcome.result, json!({ "id": root, "deleted_teams": 2 }));
    assert_eq!(outcome.changes.len(), 2);
    assert_eq!(outcome.events.len(), 1);
    assert_eq!(
        outcome.changes[1].previous_state,
        Some(json!({ "name": "Chor" }))
    );
    assert_eq!(outcome.changes[1].object_id, child);
    assert_nothing_written(&pool).await;

    for (caller, target) in [(&outsider, root), (&member, Uuid::new_v4())] {
        let error = delete(&frame, caller, target, Run::DryRun)
            .await
            .unwrap_err();
        assert_eq!(error["code"], ErrorCode::NotFound.as_str());
    }
}

#[sqlx::test]
async fn creating_under_a_team_that_is_being_deleted_never_leaves_a_live_team_below(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let creator = frame.test_actor(ActorKind::Person).await.unwrap();
    let deleter = frame.test_actor(ActorKind::Person).await.unwrap();
    let root = add_team(&pool, "Verein", None, &[&deleter]).await;
    let child = add_team(&pool, "Chor", Some(root), &[&creator]).await;

    // `team.create` hält die geteilte Sperre auf `child` und wartet danach auf diese Zeile:
    // Das Einfügen der Mitgliedschaft prüft den Fremdschlüssel auf `person`, und `FOR UPDATE`
    // verträgt sich nicht mit der dafür nötigen Sperre `FOR KEY SHARE`.
    let mut holding = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM person WHERE id = $1 FOR UPDATE")
        .bind(creator.id().uuid())
        .fetch_one(&mut *holding)
        .await
        .unwrap();
    let creating = tokio::spawn({
        let (frame, creator) = (frame.clone(), creator);
        async move {
            execute(
                &frame,
                &creator,
                "team.create",
                json!({ "name": "Sopran", "parent_team_id": child }),
                Run::Apply,
            )
            .await
        }
    });
    wait_until_statements_wait_for_a_lock(&pool, 1).await;

    // Das Löschen markiert `root` und stößt dann auf die Sperre der Anlage auf `child`.
    let deleting = tokio::spawn({
        let (frame, deleter) = (frame.clone(), deleter);
        async move { delete(&frame, &deleter, root, Run::Apply).await }
    });
    wait_until_statements_wait_for_a_lock(&pool, 2).await;
    holding.commit().await.unwrap();
    let created = creating.await.unwrap();
    let deleted = deleting.await.unwrap();

    let live_below_a_deleted_team: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM team child JOIN team parent ON parent.id = child.parent_team_id \
         WHERE child.deleted_at IS NULL AND parent.deleted_at IS NOT NULL",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(live_below_a_deleted_team, 0);
    assert!(live_team_names(&pool).await.is_empty());
    // Die Anlage war zuerst an der Sperre; das neue Team wird dann mitgelöscht.
    created.unwrap();
    assert_eq!(deleted.unwrap()["deleted_teams"], 3);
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
    let delete = operations
        .as_array()
        .unwrap()
        .iter()
        .find(|operation| operation["name"] == "team.delete")
        .unwrap();
    insta::assert_json_snapshot!(delete);
}
