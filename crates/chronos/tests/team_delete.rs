//! Löschzustand von Teams (#33) gegen echtes PostgreSQL: `delete_team_tree` und der Schutz
//! gegen gleichzeitig angelegte Unter-Teams.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use std::time::Duration;

use chronos_domain::teams::{self, TeamId};
use sqlx::PgPool;
use uuid::Uuid;

async fn insert_team(pool: &PgPool, name: &str, parent: Option<TeamId>) -> TeamId {
    let id: Uuid =
        sqlx::query_scalar("INSERT INTO team (name, parent_team_id) VALUES ($1, $2) RETURNING id")
            .bind(name)
            .bind(parent.map(TeamId::uuid))
            .fetch_one(pool)
            .await
            .unwrap();
    TeamId::new(id)
}

#[derive(Debug, PartialEq, Eq)]
struct Deletion {
    group_id: Option<Uuid>,
    deleted_at: Option<String>,
}

impl Deletion {
    fn alive() -> Self {
        Self {
            group_id: None,
            deleted_at: None,
        }
    }
}

async fn deletion_of(pool: &PgPool, team: TeamId) -> Deletion {
    let (group_id, deleted_at): (Option<Uuid>, Option<String>) =
        sqlx::query_as("SELECT deletion_group_id, deleted_at::text FROM team WHERE id = $1")
            .bind(team.uuid())
            .fetch_one(pool)
            .await
            .unwrap();
    Deletion {
        group_id,
        deleted_at,
    }
}

async fn delete(pool: &PgPool, team: TeamId) -> teams::DeletedTeams {
    let mut tx = pool.begin().await.unwrap();
    let deleted = teams::delete_team_tree(&mut tx, team).await.unwrap();
    tx.commit().await.unwrap();
    deleted
}

#[sqlx::test]
async fn marks_team_and_all_descendants_with_one_group_and_time(pool: PgPool) {
    let root = insert_team(&pool, "Chor", None).await;
    let child = insert_team(&pool, "Sopran", Some(root)).await;
    let grandchild = insert_team(&pool, "Solo", Some(child)).await;
    let sibling = insert_team(&pool, "Alt", Some(root)).await;
    let unrelated = insert_team(&pool, "Band", None).await;

    let deleted = delete(&pool, root).await;

    assert_eq!(deleted.team_ids.len(), 4);
    assert_eq!(deleted.team_ids[0], root);
    let first = deletion_of(&pool, root).await;
    assert_eq!(first.group_id, Some(deleted.group_id));
    assert!(first.deleted_at.is_some());
    for team in [child, grandchild, sibling] {
        assert!(deleted.team_ids.contains(&team));
        assert_eq!(deletion_of(&pool, team).await, first);
    }
    assert_eq!(deletion_of(&pool, unrelated).await, Deletion::alive());
}

#[sqlx::test]
async fn deleting_a_child_leaves_parent_and_siblings_alive(pool: PgPool) {
    let root = insert_team(&pool, "Chor", None).await;
    let child = insert_team(&pool, "Sopran", Some(root)).await;
    let sibling = insert_team(&pool, "Alt", Some(root)).await;

    let deleted = delete(&pool, child).await;

    assert_eq!(deleted.team_ids, vec![child]);
    assert_eq!(deletion_of(&pool, root).await, Deletion::alive());
    assert_eq!(deletion_of(&pool, sibling).await, Deletion::alive());
}

#[sqlx::test]
async fn a_second_call_on_a_deleted_team_changes_nothing(pool: PgPool) {
    let root = insert_team(&pool, "Chor", None).await;
    let child = insert_team(&pool, "Sopran", Some(root)).await;
    delete(&pool, root).await;
    let before = (
        deletion_of(&pool, root).await,
        deletion_of(&pool, child).await,
    );

    let again = delete(&pool, root).await;

    assert!(again.team_ids.is_empty());
    assert_eq!(
        (
            deletion_of(&pool, root).await,
            deletion_of(&pool, child).await
        ),
        before
    );
}

#[sqlx::test]
async fn deleting_an_unknown_team_changes_nothing(pool: PgPool) {
    let other = insert_team(&pool, "Chor", None).await;

    let deleted = delete(&pool, TeamId::new(Uuid::new_v4())).await;

    assert!(deleted.team_ids.is_empty());
    assert_eq!(deletion_of(&pool, other).await, Deletion::alive());
}

#[sqlx::test]
async fn an_earlier_deleted_branch_keeps_its_group(pool: PgPool) {
    let root = insert_team(&pool, "Chor", None).await;
    let branch = insert_team(&pool, "Sopran", Some(root)).await;
    let leaf = insert_team(&pool, "Solo", Some(branch)).await;
    let live = insert_team(&pool, "Alt", Some(root)).await;
    let earlier = delete(&pool, branch).await;
    let branch_before = deletion_of(&pool, branch).await;

    let later = delete(&pool, root).await;

    assert_ne!(earlier.group_id, later.group_id);
    assert_eq!(later.team_ids.len(), 2);
    assert!(later.team_ids.contains(&root) && later.team_ids.contains(&live));
    assert_eq!(deletion_of(&pool, branch).await, branch_before);
    assert_eq!(deletion_of(&pool, leaf).await, branch_before);
    assert_eq!(
        deletion_of(&pool, root).await.group_id,
        Some(later.group_id)
    );
    assert_eq!(
        deletion_of(&pool, live).await.group_id,
        Some(later.group_id)
    );
}

#[sqlx::test]
async fn a_descendant_inserted_between_two_levels_is_deleted_too(pool: PgPool) {
    let root = insert_team(&pool, "Chor", None).await;
    let first = insert_team(&pool, "Sopran", Some(root)).await;

    // Die Sperre hält die Ebenenabfrage fest, nachdem sie ihren Snapshot genommen hat. Das
    // Team, das in dieser Zeit unter `root` entsteht, kann sie nicht mehr sehen; erst die
    // nächste Ebenenabfrage findet es.
    let mut blocker = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM team WHERE id = $1 FOR UPDATE")
        .bind(first.uuid())
        .fetch_one(&mut *blocker)
        .await
        .unwrap();
    let deleting = tokio::spawn({
        let pool = pool.clone();
        async move { delete(&pool, root).await }
    });
    wait_until_a_statement_waits_for_a_lock(&pool).await;

    let late = insert_team(&pool, "Alt", Some(root)).await;
    blocker.commit().await.unwrap();
    let deleted = deleting.await.unwrap();

    assert!(deleted.team_ids.contains(&late));
    assert_eq!(
        deletion_of(&pool, late).await.group_id,
        Some(deleted.group_id)
    );
    assert_eq!(deleted.team_ids.len(), 3);
}

async fn wait_until_a_statement_waits_for_a_lock(pool: &PgPool) {
    for _ in 0..100 {
        let waiting: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM pg_stat_activity \
             WHERE datname = current_database() AND wait_event_type = 'Lock'",
        )
        .fetch_one(pool)
        .await
        .unwrap();
        if waiting > 0 {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("no statement waited for the lock within five seconds");
}
