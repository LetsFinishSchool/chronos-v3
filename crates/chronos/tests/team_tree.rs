//! Team-Baum (#186): Zyklenschutz im Schema und Baumabfragen gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use sqlx::PgPool;
use uuid::Uuid;

const CHECK_VIOLATION: &str = "23514";

async fn insert_team(pool: &PgPool, name: &str, parent: Option<Uuid>) -> Uuid {
    sqlx::query_scalar("INSERT INTO team (name, parent_team_id) VALUES ($1, $2) RETURNING id")
        .bind(name)
        .bind(parent)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn set_parent(pool: &PgPool, team: Uuid, parent: Option<Uuid>) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE team SET parent_team_id = $2 WHERE id = $1")
        .bind(team)
        .bind(parent)
        .execute(pool)
        .await
        .map(|_| ())
}

fn violated_constraint(result: Result<(), sqlx::Error>) -> (String, String) {
    let error = result.expect_err("update must be rejected");
    let database_error = error.as_database_error().expect("database error");
    (
        database_error.code().expect("sqlstate").into_owned(),
        database_error
            .constraint()
            .expect("constraint name")
            .to_owned(),
    )
}

fn assert_rejected(result: Result<(), sqlx::Error>, constraint: &str) {
    assert_eq!(
        violated_constraint(result),
        (CHECK_VIOLATION.to_owned(), constraint.to_owned())
    );
}

#[sqlx::test]
async fn team_cannot_be_its_own_parent(pool: PgPool) {
    let team = insert_team(&pool, "A", None).await;
    assert_rejected(
        set_parent(&pool, team, Some(team)).await,
        "team_not_own_parent",
    );
}

#[sqlx::test]
async fn team_cannot_be_created_as_its_own_parent(pool: PgPool) {
    let id = Uuid::new_v4();
    let result = sqlx::query("INSERT INTO team (id, name, parent_team_id) VALUES ($1, 'A', $1)")
        .bind(id)
        .execute(&pool)
        .await
        .map(|_| ());
    assert_rejected(result, "team_not_own_parent");
}

#[sqlx::test]
async fn two_team_cycle_is_rejected(pool: PgPool) {
    let a = insert_team(&pool, "A", None).await;
    let b = insert_team(&pool, "B", Some(a)).await;
    assert_rejected(set_parent(&pool, a, Some(b)).await, "team_acyclic");
}

#[sqlx::test]
async fn three_team_cycle_is_rejected(pool: PgPool) {
    let a = insert_team(&pool, "A", None).await;
    let b = insert_team(&pool, "B", Some(a)).await;
    let c = insert_team(&pool, "C", Some(b)).await;
    assert_rejected(set_parent(&pool, a, Some(c)).await, "team_acyclic");
}

#[sqlx::test]
async fn rejected_cycle_leaves_the_tree_unchanged(pool: PgPool) {
    let a = insert_team(&pool, "A", None).await;
    let b = insert_team(&pool, "B", Some(a)).await;
    let _ = set_parent(&pool, a, Some(b)).await;
    let parent: Option<Uuid> = sqlx::query_scalar("SELECT parent_team_id FROM team WHERE id = $1")
        .bind(a)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(parent, None);
}

#[sqlx::test]
async fn moving_a_subtree_into_another_branch_works(pool: PgPool) {
    let root = insert_team(&pool, "Wurzel", None).await;
    let left = insert_team(&pool, "Links", Some(root)).await;
    let left_child = insert_team(&pool, "Links-Kind", Some(left)).await;
    let right = insert_team(&pool, "Rechts", Some(root)).await;

    set_parent(&pool, left, Some(right)).await.unwrap();
    set_parent(&pool, left_child, Some(root)).await.unwrap();
    set_parent(&pool, left_child, None).await.unwrap();
}

#[sqlx::test]
async fn updating_other_columns_is_not_blocked(pool: PgPool) {
    let a = insert_team(&pool, "A", None).await;
    let _b = insert_team(&pool, "B", Some(a)).await;
    sqlx::query("UPDATE team SET name = 'A2' WHERE id = $1")
        .bind(a)
        .execute(&pool)
        .await
        .unwrap();
}

#[sqlx::test]
async fn parent_index_exists(pool: PgPool) {
    let index: Option<String> = sqlx::query_scalar(
        "SELECT indexname FROM pg_indexes WHERE tablename = 'team' AND indexname = 'team_parent'",
    )
    .fetch_optional(&pool)
    .await
    .unwrap();
    assert_eq!(index.as_deref(), Some("team_parent"));
}
