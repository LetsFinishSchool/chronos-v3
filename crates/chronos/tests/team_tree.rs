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

mod queries {
    use chronos_domain::teams::{self, TeamId};

    use super::*;

    fn ids(teams: &[Uuid]) -> Vec<TeamId> {
        teams.iter().copied().map(TeamId::new).collect()
    }

    async fn ancestors(pool: &PgPool, team: Uuid) -> Vec<TeamId> {
        let mut conn = pool.acquire().await.unwrap();
        teams::ancestors_of(&mut conn, TeamId::new(team))
            .await
            .unwrap()
    }

    async fn descendants(pool: &PgPool, team: Uuid) -> Vec<TeamId> {
        let mut conn = pool.acquire().await.unwrap();
        teams::descendants_of(&mut conn, TeamId::new(team))
            .await
            .unwrap()
    }

    #[sqlx::test]
    async fn chain_of_ten_levels_in_both_directions(pool: PgPool) {
        let mut chain = vec![insert_team(&pool, "Ebene 0", None).await];
        for level in 1..10 {
            let parent = *chain.last().unwrap();
            chain.push(insert_team(&pool, &format!("Ebene {level}"), Some(parent)).await);
        }
        let side_branch = insert_team(&pool, "Nebenast", None).await;
        insert_team(&pool, "Nebenast-Kind", Some(side_branch)).await;

        let leaf = chain[9];
        let expected_ancestors: Vec<Uuid> = chain[..9].iter().rev().copied().collect();
        assert_eq!(ancestors(&pool, leaf).await, ids(&expected_ancestors));
        assert_eq!(descendants(&pool, chain[0]).await, ids(&chain[1..]));
        assert_eq!(descendants(&pool, chain[5]).await, ids(&chain[6..]));
        assert_eq!(descendants(&pool, leaf).await, vec![]);
        assert_eq!(ancestors(&pool, chain[0]).await, vec![]);
    }

    #[sqlx::test]
    async fn wide_tree_is_depth_first_with_siblings_by_name_then_id(pool: PgPool) {
        let root = insert_team(&pool, "Wurzel", None).await;
        // Absichtlich nicht in Namensreihenfolge angelegt.
        let c = insert_team(&pool, "C", Some(root)).await;
        let a = insert_team(&pool, "A", Some(root)).await;
        let b = insert_team(&pool, "B", Some(root)).await;
        let a2 = insert_team(&pool, "A2", Some(a)).await;
        let a1 = insert_team(&pool, "A1", Some(a)).await;
        let a1x = insert_team(&pool, "X", Some(a1)).await;
        let c1 = insert_team(&pool, "C1", Some(c)).await;
        let mut twins = [
            insert_team(&pool, "Zwilling", Some(b)).await,
            insert_team(&pool, "Zwilling", Some(b)).await,
        ];
        twins.sort();
        let other_root = insert_team(&pool, "Fremd", None).await;
        let foreign_child = insert_team(&pool, "A", Some(other_root)).await;

        let expected = vec![a, a1, a1x, a2, b, twins[0], twins[1], c, c1];
        assert_eq!(descendants(&pool, root).await, ids(&expected));
        assert_eq!(descendants(&pool, a).await, ids(&[a1, a1x, a2]));
        assert_eq!(ancestors(&pool, a1x).await, ids(&[a1, a, root]));
        assert_eq!(ancestors(&pool, twins[1]).await, ids(&[b, root]));

        assert!(
            !descendants(&pool, root)
                .await
                .contains(&TeamId::new(other_root))
        );
        assert!(
            !descendants(&pool, root)
                .await
                .contains(&TeamId::new(foreign_child))
        );
        assert!(
            !ancestors(&pool, a1x)
                .await
                .contains(&TeamId::new(other_root))
        );
    }

    #[sqlx::test]
    async fn unknown_team_has_no_relatives(pool: PgPool) {
        let unknown = Uuid::new_v4();
        assert_eq!(ancestors(&pool, unknown).await, vec![]);
        assert_eq!(descendants(&pool, unknown).await, vec![]);
    }

    #[sqlx::test]
    async fn queries_follow_a_moved_subtree(pool: PgPool) {
        let left = insert_team(&pool, "Links", None).await;
        let right = insert_team(&pool, "Rechts", None).await;
        let child = insert_team(&pool, "Kind", Some(left)).await;
        let grandchild = insert_team(&pool, "Enkel", Some(child)).await;

        set_parent(&pool, child, Some(right)).await.unwrap();

        assert_eq!(descendants(&pool, left).await, vec![]);
        assert_eq!(descendants(&pool, right).await, ids(&[child, grandchild]));
        assert_eq!(ancestors(&pool, grandchild).await, ids(&[child, right]));
    }

    async fn delete(pool: &PgPool, team: Uuid) {
        let mut conn = pool.acquire().await.unwrap();
        teams::delete_team_tree(&mut conn, TeamId::new(team))
            .await
            .unwrap();
    }

    #[sqlx::test]
    async fn deleted_branch_is_missing_from_descendants(pool: PgPool) {
        let root = insert_team(&pool, "Wurzel", None).await;
        let kept = insert_team(&pool, "A", Some(root)).await;
        let kept_child = insert_team(&pool, "A1", Some(kept)).await;
        let deleted = insert_team(&pool, "B", Some(root)).await;
        insert_team(&pool, "B1", Some(deleted)).await;
        let after = insert_team(&pool, "C", Some(root)).await;

        delete(&pool, deleted).await;

        assert_eq!(
            descendants(&pool, root).await,
            ids(&[kept, kept_child, after])
        );
        assert_eq!(descendants(&pool, deleted).await, vec![]);
    }

    #[sqlx::test]
    async fn deleted_ancestors_are_missing_but_live_ones_above_remain(pool: PgPool) {
        let root = insert_team(&pool, "Wurzel", None).await;
        let middle = insert_team(&pool, "Mitte", Some(root)).await;
        let leaf = insert_team(&pool, "Blatt", Some(middle)).await;
        let sibling = insert_team(&pool, "Geschwister", Some(root)).await;

        assert_eq!(ancestors(&pool, leaf).await, ids(&[middle, root]));

        delete(&pool, middle).await;

        assert_eq!(ancestors(&pool, leaf).await, ids(&[root]));
        assert_eq!(ancestors(&pool, sibling).await, ids(&[root]));
    }
}
