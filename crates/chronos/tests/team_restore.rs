//! Operation `team.restore` (#411) über den Rahmen gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

// Bindet `chronos-domain` ein, damit `team.restore` im Verzeichnis der Operationen steht.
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

async fn add_appointment(pool: &PgPool, team: Uuid, title: &str, status: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO appointment (team_id, kind, title, starts_at, ends_at, time_zone, status) \
         VALUES ($1, 'meeting', $2, now() + interval '1 day', now() + interval '2 days', \
                 'Europe/Berlin', $3) RETURNING id",
    )
    .bind(team)
    .bind(title)
    .bind(status)
    .fetch_one(pool)
    .await
    .unwrap()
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

async fn delete(frame: &Frame, caller: &Principal, team: Uuid) -> Result<Value, Value> {
    execute(
        frame,
        caller,
        "team.delete",
        json!({ "team_id": team }),
        Run::Apply,
    )
    .await
}

async fn restore(frame: &Frame, caller: &Principal, team: Uuid, run: Run) -> Result<Value, Value> {
    execute(
        frame,
        caller,
        "team.restore",
        json!({ "team_id": team }),
        run,
    )
    .await
}

/// Löschzustand einer Zeile von `team` oder `appointment`: Zeitpunkt gesetzt, Gruppenkennung.
async fn deletion(pool: &PgPool, table: &str, id: Uuid) -> (bool, Option<Uuid>) {
    let sql = match table {
        "team" => "SELECT deleted_at IS NOT NULL, deletion_group_id FROM team WHERE id = $1",
        "appointment" => {
            "SELECT deleted_at IS NOT NULL, deletion_group_id FROM appointment WHERE id = $1"
        }
        other => panic!("unknown table {other}"),
    };
    sqlx::query_as(sql).bind(id).fetch_one(pool).await.unwrap()
}

async fn age_deletion(pool: &PgPool, team: Uuid, days: i32) {
    sqlx::query("UPDATE team SET deleted_at = now() - make_interval(days => $2) WHERE id = $1")
        .bind(team)
        .bind(days)
        .execute(pool)
        .await
        .unwrap();
}

async fn history_count(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM history")
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn outbox_count(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM outbox")
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn restore_events_and_history(pool: &PgPool) -> (i64, i64) {
    let history = sqlx::query_scalar("SELECT count(*) FROM history WHERE action = 'team.restore'")
        .fetch_one(pool)
        .await
        .unwrap();
    let events = sqlx::query_scalar("SELECT count(*) FROM outbox WHERE event = 'team.restored'")
        .fetch_one(pool)
        .await
        .unwrap();
    (history, events)
}

#[sqlx::test]
async fn restores_a_team_with_two_sub_teams_and_three_appointments(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let member = frame.test_actor(ActorKind::Person).await.unwrap();
    let root = add_team(&pool, "Verein", None, &[&member]).await;
    let chor = add_team(&pool, "Chor", Some(root), &[]).await;
    let band = add_team(&pool, "Band", Some(root), &[]).await;
    let a1 = add_appointment(&pool, root, "Vorstand", "planned").await;
    let a2 = add_appointment(&pool, chor, "Probe", "cancelled").await;
    let a3 = add_appointment(&pool, band, "Auftritt", "planned").await;
    delete(&frame, &member, root).await.unwrap();
    let (_, group) = deletion(&pool, "team", root).await;
    let correlation_id = Uuid::new_v4();

    let outcome = frame
        .execute(
            &member,
            "team.restore",
            json!({ "team_id": root }),
            correlation_id,
            Run::Apply,
        )
        .await
        .unwrap();

    assert!(outcome.applied);
    assert_eq!(
        outcome.result,
        json!({ "id": root, "restored_teams": 3, "restored_appointments": 3 })
    );
    for id in [root, chor, band] {
        assert_eq!(deletion(&pool, "team", id).await, (false, None));
    }
    for id in [a1, a2, a3] {
        assert_eq!(deletion(&pool, "appointment", id).await, (false, None));
    }
    let status: String = sqlx::query_scalar("SELECT status FROM appointment WHERE id = $1")
        .bind(a2)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        status, "cancelled",
        "a cancelled appointment stays cancelled"
    );

    let history: Vec<(Uuid, Uuid, Option<Uuid>)> = sqlx::query_as(
        "SELECT object_id, correlation_id, bundle_id FROM history \
         WHERE action = 'team.restore' AND object_kind = 'team' ORDER BY object_id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    let mut expected: Vec<_> = [root, chor, band]
        .into_iter()
        .map(|team| (team, correlation_id, group))
        .collect();
    expected.sort();
    assert_eq!(history, expected);

    let events: Vec<Value> =
        sqlx::query_scalar("SELECT payload FROM outbox WHERE event = 'team.restored'")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0]["id"], json!(root));
    assert_eq!(events[0]["name"], "Verein");
    assert_eq!(events[0]["deletion_group_id"], json!(group));
    assert_eq!(
        events[0]["team_ids"][0],
        json!(root),
        "the team itself first"
    );
    assert_eq!(events[0]["team_ids"].as_array().unwrap().len(), 3);
    assert_eq!(events[0]["restored_appointments"], 3);

    let listed = execute(&frame, &member, "team.list", json!({}), Run::Apply)
        .await
        .unwrap();
    let listed_ids: Vec<&Value> = listed["teams"]
        .as_array()
        .unwrap()
        .iter()
        .map(|team| &team["id"])
        .collect();
    assert!(listed_ids.contains(&&json!(root)));
}

#[sqlx::test]
async fn restoring_a_sub_team_takes_only_its_branch_and_leaves_earlier_deletions(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let member = frame.test_actor(ActorKind::Person).await.unwrap();
    let root = add_team(&pool, "Verein", None, &[&member]).await;
    let chor = add_team(&pool, "Chor", Some(root), &[&member]).await;
    let sopran = add_team(&pool, "Sopran", Some(chor), &[&member]).await;
    let earlier = add_team(&pool, "Früher", Some(chor), &[&member]).await;
    let earlier_child = add_team(&pool, "Früher Kind", Some(earlier), &[]).await;
    let band = add_team(&pool, "Band", Some(root), &[]).await;
    let in_chor = add_appointment(&pool, chor, "Probe", "planned").await;
    let in_sopran = add_appointment(&pool, sopran, "Stimmbildung", "planned").await;
    let single = add_appointment(&pool, chor, "Einzeln", "planned").await;
    let in_earlier = add_appointment(&pool, earlier, "Alt", "planned").await;
    delete(&frame, &member, earlier).await.unwrap();
    execute(
        &frame,
        &member,
        "appointment.delete",
        json!({ "id": single }),
        Run::Apply,
    )
    .await
    .unwrap();
    delete(&frame, &member, chor).await.unwrap();
    let band_group = deletion(&pool, "team", band).await;
    assert_eq!(band_group, (false, None));
    let earlier_group = deletion(&pool, "team", earlier).await;

    let result = restore(&frame, &member, chor, Run::Apply).await.unwrap();

    assert_eq!(
        result,
        json!({ "id": chor, "restored_teams": 2, "restored_appointments": 2 })
    );
    for id in [chor, sopran] {
        assert_eq!(deletion(&pool, "team", id).await, (false, None));
    }
    for id in [in_chor, in_sopran] {
        assert_eq!(deletion(&pool, "appointment", id).await, (false, None));
    }
    assert_eq!(deletion(&pool, "team", earlier).await, earlier_group);
    assert!(earlier_group.0);
    assert!(deletion(&pool, "team", earlier_child).await.0);
    assert!(deletion(&pool, "appointment", in_earlier).await.0);
    assert!(
        deletion(&pool, "appointment", single).await.0,
        "an appointment deleted on its own stays deleted"
    );
}

#[sqlx::test]
async fn a_deleted_parent_blocks_restoring_and_nothing_changes(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let member = frame.test_actor(ActorKind::Person).await.unwrap();
    let root = add_team(&pool, "Verein", None, &[&member]).await;
    let chor = add_team(&pool, "Chor", Some(root), &[&member]).await;
    let appointment = add_appointment(&pool, chor, "Probe", "planned").await;
    delete(&frame, &member, chor).await.unwrap();
    delete(&frame, &member, root).await.unwrap();
    let before = deletion(&pool, "team", chor).await;
    let history_before = history_count(&pool).await;
    let events_before = outbox_count(&pool).await;

    let error = restore(&frame, &member, chor, Run::Apply)
        .await
        .unwrap_err();

    assert_eq!(error["code"], ErrorCode::ValidationError.as_str());
    assert_eq!(
        error["params"],
        json!({ "field": "team", "reason": "parent_deleted" })
    );
    assert_eq!(deletion(&pool, "team", chor).await, before);
    assert!(deletion(&pool, "appointment", appointment).await.0);
    assert_eq!(history_count(&pool).await, history_before);
    assert_eq!(outbox_count(&pool).await, events_before);

    restore(&frame, &member, root, Run::Apply).await.unwrap();
    assert_eq!(deletion(&pool, "team", root).await, (false, None));
    assert!(
        deletion(&pool, "team", chor).await.0,
        "the sub-team deleted earlier stays deleted"
    );
    restore(&frame, &member, chor, Run::Apply).await.unwrap();
    assert_eq!(deletion(&pool, "team", chor).await, (false, None));
}

#[sqlx::test]
async fn the_retention_period_is_thirty_days(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let member = frame.test_actor(ActorKind::Person).await.unwrap();
    let young = add_team(&pool, "Jung", None, &[&member]).await;
    let old = add_team(&pool, "Alt", None, &[&member]).await;
    delete(&frame, &member, young).await.unwrap();
    delete(&frame, &member, old).await.unwrap();
    age_deletion(&pool, young, 29).await;
    age_deletion(&pool, old, 31).await;

    let expired = restore(&frame, &member, old, Run::Apply).await.unwrap_err();
    let in_time = restore(&frame, &member, young, Run::Apply).await.unwrap();

    assert_eq!(expired["code"], ErrorCode::NotFound.as_str());
    assert_eq!(expired["params"], json!({}));
    assert_eq!(in_time["restored_teams"], 1);
    assert!(deletion(&pool, "team", old).await.0);
}

#[sqlx::test]
async fn non_member_unknown_living_and_guest_get_the_same_not_found(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let member = frame.test_actor(ActorKind::Person).await.unwrap();
    let outsider = frame.test_actor(ActorKind::Person).await.unwrap();
    let guest = frame.test_actor(ActorKind::Guest).await.unwrap();
    let gone = add_team(&pool, "Weg", None, &[&member, &guest]).await;
    let living = add_team(&pool, "Lebt", None, &[&member]).await;
    delete(&frame, &member, gone).await.unwrap();
    let deleted_before = deletion(&pool, "team", gone).await;
    let events_before = restore_events_and_history(&pool).await;
    let cases = [
        ("non-member", &outsider, gone),
        ("unknown", &member, Uuid::new_v4()),
        ("living", &member, living),
        ("guest", &guest, gone),
    ];

    for (case, caller, target) in cases {
        let error = restore(&frame, caller, target, Run::Apply)
            .await
            .unwrap_err();
        assert_eq!(error["code"], ErrorCode::NotFound.as_str(), "{case}");
        assert_eq!(error["params"], json!({}), "{case}");
    }

    assert_eq!(deletion(&pool, "team", gone).await, deleted_before);
    assert_eq!(restore_events_and_history(&pool).await, events_before);
}

#[sqlx::test]
async fn only_a_membership_in_the_deleted_team_itself_gives_the_right_to_restore(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let deep = frame.test_actor(ActorKind::Person).await.unwrap();
    let upper = frame.test_actor(ActorKind::Person).await.unwrap();
    let owner = frame.test_actor(ActorKind::Person).await.unwrap();
    let root = add_team(&pool, "Verein", None, &[&upper]).await;
    let chor = add_team(&pool, "Chor", Some(root), &[&deep]).await;
    let outer = add_team(&pool, "Fremd", None, &[&upper]).await;
    let alone = add_team(&pool, "Allein", Some(outer), &[&owner]).await;
    delete(&frame, &upper, root).await.unwrap();
    delete(&frame, &owner, alone).await.unwrap();

    // Keine Vererbung (#481): Das lebende Oberteam von `alone` und das gelöschte Unter-Team
    // `chor` geben kein Recht auf ein anderes Team.
    let from_living_parent = restore(&frame, &upper, alone, Run::Apply)
        .await
        .unwrap_err();
    let from_sub_team = restore(&frame, &deep, root, Run::Apply).await.unwrap_err();
    let parent_still_deleted = restore(&frame, &deep, chor, Run::Apply).await.unwrap_err();
    let by_direct_member = restore(&frame, &upper, root, Run::Apply).await.unwrap();

    assert_eq!(from_living_parent["code"], ErrorCode::NotFound.as_str());
    assert_eq!(from_sub_team["code"], ErrorCode::NotFound.as_str());
    assert_eq!(parent_still_deleted["params"]["reason"], "parent_deleted");
    assert_eq!(by_direct_member["restored_teams"], 2);
    assert_eq!(deletion(&pool, "team", chor).await, (false, None));
}

#[sqlx::test]
async fn dry_run_returns_the_result_without_writing(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let member = frame.test_actor(ActorKind::Person).await.unwrap();
    let root = add_team(&pool, "Verein", None, &[&member]).await;
    let chor = add_team(&pool, "Chor", Some(root), &[]).await;
    let appointment = add_appointment(&pool, chor, "Probe", "planned").await;
    delete(&frame, &member, root).await.unwrap();
    let before = deletion(&pool, "team", root).await;
    let events_before = restore_events_and_history(&pool).await;

    let outcome = frame
        .execute(
            &member,
            "team.restore",
            json!({ "team_id": root }),
            Uuid::new_v4(),
            Run::DryRun,
        )
        .await
        .unwrap();

    assert!(!outcome.applied);
    assert_eq!(
        outcome.result,
        json!({ "id": root, "restored_teams": 2, "restored_appointments": 1 })
    );
    assert_eq!(outcome.changes.len(), 2);
    assert_eq!(outcome.events.len(), 1);
    assert_eq!(deletion(&pool, "team", root).await, before);
    assert!(deletion(&pool, "appointment", appointment).await.0);
    assert_eq!(restore_events_and_history(&pool).await, events_before);
}

#[sqlx::test]
async fn two_concurrent_restores_end_with_exactly_one_result(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let member = frame.test_actor(ActorKind::Person).await.unwrap();
    let other = frame.test_actor(ActorKind::Person).await.unwrap();
    let root = add_team(&pool, "Verein", None, &[&member, &other]).await;
    add_team(&pool, "Chor", Some(root), &[]).await;
    add_appointment(&pool, root, "Probe", "planned").await;
    delete(&frame, &member, root).await.unwrap();

    // Beide Aufrufe warten an der Zeilensperre des Teams, bis die zweite Transaktion endet.
    let mut holding = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM team WHERE id = $1 FOR UPDATE")
        .bind(root)
        .fetch_one(&mut *holding)
        .await
        .unwrap();
    let first = tokio::spawn({
        let (frame, member) = (frame.clone(), member);
        async move { restore(&frame, &member, root, Run::Apply).await }
    });
    let second = tokio::spawn({
        let (frame, other) = (frame.clone(), other);
        async move { restore(&frame, &other, root, Run::Apply).await }
    });
    wait_until_statements_wait_for_a_lock(&pool, 2).await;
    holding.commit().await.unwrap();
    let results = [first.await.unwrap(), second.await.unwrap()];

    let oks: Vec<_> = results.iter().filter_map(|r| r.as_ref().ok()).collect();
    let errors: Vec<_> = results.iter().filter_map(|r| r.as_ref().err()).collect();
    assert_eq!(oks.len(), 1);
    assert_eq!(oks[0]["restored_teams"], 2);
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0]["code"], ErrorCode::NotFound.as_str());
    assert_eq!(restore_events_and_history(&pool).await, (2, 1));
}

#[sqlx::test]
async fn restoring_against_deleting_the_parent_never_leaves_a_live_team_below_a_deleted_one(
    pool: PgPool,
) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let restorer = frame.test_actor(ActorKind::Person).await.unwrap();
    let deleter = frame.test_actor(ActorKind::Person).await.unwrap();
    let root = add_team(&pool, "Verein", None, &[&deleter]).await;
    let chor = add_team(&pool, "Chor", Some(root), &[&restorer]).await;
    delete(&frame, &restorer, chor).await.unwrap();

    // `team.restore` hält `FOR SHARE` auf dem Elternteil und wartet danach auf den
    // Verlaufseintrag: dessen Fremdschlüssel auf `person` verträgt sich nicht mit `FOR UPDATE`.
    let mut holding = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM person WHERE id = $1 FOR UPDATE")
        .bind(restorer.id().uuid())
        .fetch_one(&mut *holding)
        .await
        .unwrap();
    let restoring = tokio::spawn({
        let (frame, restorer) = (frame.clone(), restorer);
        async move { restore(&frame, &restorer, chor, Run::Apply).await }
    });
    wait_until_statements_wait_for_a_lock(&pool, 1).await;

    // Das Löschen des Elternteils (`FOR UPDATE`) wartet auf die geteilte Sperre.
    let deleting = tokio::spawn({
        let (frame, deleter) = (frame.clone(), deleter);
        async move { delete(&frame, &deleter, root).await }
    });
    wait_until_statements_wait_for_a_lock(&pool, 2).await;
    holding.commit().await.unwrap();
    let restored = restoring.await.unwrap();
    let deleted = deleting.await.unwrap();

    let live_below_a_deleted_team: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM team child JOIN team parent ON parent.id = child.parent_team_id \
         WHERE child.deleted_at IS NULL AND parent.deleted_at IS NOT NULL",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(live_below_a_deleted_team, 0);
    // Das Wiederherstellen war zuerst an der Sperre; das Löschen nimmt das Unter-Team mit.
    assert_eq!(restored.unwrap()["restored_teams"], 1);
    assert_eq!(deleted.unwrap()["deleted_teams"], 2);
}

#[sqlx::test]
async fn restoring_a_sub_team_holds_no_lock_on_it_while_waiting_for_the_parent(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let member = frame.test_actor(ActorKind::Person).await.unwrap();
    let root = add_team(&pool, "Verein", None, &[&member]).await;
    let chor = add_team(&pool, "Chor", Some(root), &[&member]).await;
    delete(&frame, &member, root).await.unwrap();

    // Ein gleichzeitiges `team.restore` auf das Elternteil hält dessen Zeile und will danach
    // das Kind ändern. Wartete das Kind mit gehaltener eigener Sperre, verklemmten sich beide.
    let mut holding = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM team WHERE id = $1 FOR UPDATE")
        .bind(root)
        .fetch_one(&mut *holding)
        .await
        .unwrap();
    let restoring = tokio::spawn({
        let (frame, member) = (frame.clone(), member);
        async move { restore(&frame, &member, chor, Run::Apply).await }
    });
    wait_until_statements_wait_for_a_lock(&pool, 1).await;

    let child_is_free: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM team WHERE id = $1 FOR UPDATE NOWAIT")
            .bind(chor)
            .fetch_optional(&pool)
            .await
            .unwrap();
    holding.commit().await.unwrap();
    let error = restoring.await.unwrap().unwrap_err();

    assert_eq!(child_is_free, Some(chor));
    assert_eq!(error["params"]["reason"], "parent_deleted");
}

#[sqlx::test]
async fn restoring_parent_and_child_at_once_ends_without_an_internal_error(pool: PgPool) {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let member = frame.test_actor(ActorKind::Person).await.unwrap();
    let root = add_team(&pool, "Verein", None, &[&member]).await;
    let chor = add_team(&pool, "Chor", Some(root), &[&member]).await;
    delete(&frame, &member, root).await.unwrap();

    let (parent, child) = tokio::join!(
        restore(&frame, &member, root, Run::Apply),
        restore(&frame, &member, chor, Run::Apply)
    );

    assert_eq!(parent.unwrap()["restored_teams"], 2);
    let error = child.unwrap_err();
    assert!(
        error["code"] == ErrorCode::NotFound.as_str()
            || error["params"]["reason"] == "parent_deleted",
        "{error}"
    );
    assert_eq!(deletion(&pool, "team", chor).await, (false, None));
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
    let restore = operations
        .as_array()
        .unwrap()
        .iter()
        .find(|operation| operation["name"] == "team.restore")
        .unwrap();
    insta::assert_json_snapshot!(restore);
}
