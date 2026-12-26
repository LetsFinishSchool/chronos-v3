//! Abfragen des Fachbereichs „Teams und Mitglieder“ (#92) gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use chronos_core::PersonId;
use chronos_domain::teams::{self, TeamId};
use sqlx::PgPool;
use uuid::Uuid;

async fn insert_person(pool: &PgPool) -> PersonId {
    let id: Uuid = sqlx::query_scalar("INSERT INTO person (kind) VALUES ('person') RETURNING id")
        .fetch_one(pool)
        .await
        .unwrap();
    PersonId::new(id)
}

#[sqlx::test]
async fn creates_and_finds_team(pool: PgPool) {
    let mut conn = pool.acquire().await.unwrap();
    let team = teams::create_team(&mut conn, "Jugendchor", None)
        .await
        .unwrap();
    assert_eq!(team.name, "Jugendchor");
    assert_eq!(team.parent_team_id, None);
    assert_eq!(
        teams::find_team(&mut conn, team.id).await.unwrap(),
        Some(team)
    );
}

#[sqlx::test]
async fn finds_no_unknown_team(pool: PgPool) {
    let mut conn = pool.acquire().await.unwrap();
    let unknown = TeamId::new(Uuid::new_v4());
    assert_eq!(teams::find_team(&mut conn, unknown).await.unwrap(), None);
}

#[sqlx::test]
async fn adds_member_once(pool: PgPool) {
    let person = insert_person(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let team = teams::create_team(&mut conn, "Jugendchor", None)
        .await
        .unwrap();

    assert!(teams::add_member(&mut conn, team.id, person).await.unwrap());
    assert!(!teams::add_member(&mut conn, team.id, person).await.unwrap());
    assert_eq!(
        teams::members_of(&mut conn, team.id).await.unwrap(),
        vec![person]
    );
}

#[sqlx::test]
async fn rejects_team_name_outside_the_limits(pool: PgPool) {
    let mut conn = pool.acquire().await.unwrap();
    assert!(teams::create_team(&mut conn, "", None).await.is_err());
    let too_long = "x".repeat(teams::TEAM_NAME_MAX_CHARS + 1);
    assert!(
        teams::create_team(&mut conn, &too_long, None)
            .await
            .is_err()
    );
    let longest = "x".repeat(teams::TEAM_NAME_MAX_CHARS);
    assert!(teams::create_team(&mut conn, &longest, None).await.is_ok());
}

#[sqlx::test]
async fn lists_only_the_teams_of_the_person_sorted_by_name(pool: PgPool) {
    let person = insert_person(&pool).await;
    let stranger = insert_person(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    let chor = teams::create_team(&mut conn, "Chor", None).await.unwrap();
    let band = teams::create_team(&mut conn, "Band", None).await.unwrap();
    let foreign = teams::create_team(&mut conn, "Fremd", None).await.unwrap();
    teams::add_member(&mut conn, chor.id, person).await.unwrap();
    teams::add_member(&mut conn, band.id, person).await.unwrap();
    teams::add_member(&mut conn, foreign.id, stranger)
        .await
        .unwrap();

    assert_eq!(
        teams::teams_of(&mut conn, person).await.unwrap(),
        vec![band, chor]
    );
}

#[sqlx::test]
async fn lists_nothing_without_membership(pool: PgPool) {
    let person = insert_person(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    teams::create_team(&mut conn, "Chor", None).await.unwrap();

    assert!(teams::teams_of(&mut conn, person).await.unwrap().is_empty());
}

/// Ein Gast mit gültigem Team-Link: Seine Mitgliedschaften zählen nur, solange der Link gilt
/// (#447). Gibt Gast und Kennung des Links zurück.
async fn insert_guest_with_link(pool: &PgPool) -> (PersonId, Uuid) {
    let creator: Uuid =
        sqlx::query_scalar("INSERT INTO person (kind) VALUES ('person') RETURNING id")
            .fetch_one(pool)
            .await
            .unwrap();
    let team: Uuid =
        sqlx::query_scalar("INSERT INTO team (name) VALUES ('Einladung') RETURNING id")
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
    let id: Uuid = sqlx::query_scalar("INSERT INTO person (kind) VALUES ('guest') RETURNING id")
        .fetch_one(pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO guest (person_id, link_id, session_hash, return_hash) \
         VALUES ($1, $2, sha256(gen_random_uuid()::text::bytea), \
                 sha256(gen_random_uuid()::text::bytea))",
    )
    .bind(id)
    .bind(link)
    .execute(pool)
    .await
    .unwrap();
    (PersonId::new(id), link)
}

async fn insert_guest(pool: &PgPool) -> PersonId {
    insert_guest_with_link(pool).await.0
}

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

/// Verein ─┬─ Chor ─┬─ Sopran ── Sopran 1
///         │        └─ Alt
///         └─ Orchester ── Streicher
struct Tree {
    club: TeamId,
    choir: TeamId,
    soprano: TeamId,
    soprano_one: TeamId,
    alto: TeamId,
    orchestra: TeamId,
    strings: TeamId,
}

async fn tree(pool: &PgPool) -> Tree {
    let club = insert_team(pool, "Verein", None).await;
    let choir = insert_team(pool, "Chor", Some(club)).await;
    let soprano = insert_team(pool, "Sopran", Some(choir)).await;
    let soprano_one = insert_team(pool, "Sopran 1", Some(soprano)).await;
    let alto = insert_team(pool, "Alt", Some(choir)).await;
    let orchestra = insert_team(pool, "Orchester", Some(club)).await;
    let strings = insert_team(pool, "Streicher", Some(orchestra)).await;
    Tree {
        club,
        choir,
        soprano,
        soprano_one,
        alto,
        orchestra,
        strings,
    }
}

async fn member_of(pool: &PgPool, person: PersonId, candidates: &[TeamId]) -> Vec<bool> {
    let mut conn = pool.acquire().await.unwrap();
    let mut answers = Vec::new();
    for team in candidates {
        answers.push(teams::is_member(&mut conn, person, *team).await.unwrap());
    }
    answers
}

#[sqlx::test]
async fn person_in_a_grandchild_is_member_of_that_team_only(pool: PgPool) {
    let person = insert_person(&pool).await;
    let tree = tree(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    teams::add_member(&mut conn, tree.soprano_one, person)
        .await
        .unwrap();

    let answers = member_of(
        &pool,
        person,
        &[
            tree.soprano_one,
            tree.soprano,
            tree.choir,
            tree.club,
            tree.alto,
            tree.orchestra,
            tree.strings,
        ],
    )
    .await;

    assert_eq!(answers, [true, false, false, false, false, false, false]);
}

#[sqlx::test]
async fn membership_has_no_effect_on_other_teams_of_the_tree(pool: PgPool) {
    let person = insert_person(&pool).await;
    let tree = tree(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    teams::add_member(&mut conn, tree.choir, person)
        .await
        .unwrap();

    let answers = member_of(
        &pool,
        person,
        &[tree.club, tree.choir, tree.soprano, tree.soprano_one],
    )
    .await;

    assert_eq!(answers, [false, true, false, false]);
}

#[sqlx::test]
async fn a_guest_membership_ends_with_its_link_everywhere(pool: PgPool) {
    let (guest, link) = insert_guest_with_link(&pool).await;
    let tree = tree(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    teams::add_member(&mut conn, tree.soprano_one, guest)
        .await
        .unwrap();
    assert!(
        teams::is_member(&mut conn, guest, tree.soprano_one)
            .await
            .unwrap()
    );
    assert!(
        teams::lock_member_team_shared(&mut conn, guest, tree.soprano_one)
            .await
            .unwrap()
    );
    assert_eq!(teams::teams_of(&mut conn, guest).await.unwrap().len(), 1);

    sqlx::query("UPDATE invite_link SET revoked_at = now() WHERE id = $1")
        .bind(link)
        .execute(&pool)
        .await
        .unwrap();

    assert!(
        !teams::is_member(&mut conn, guest, tree.soprano_one)
            .await
            .unwrap()
    );
    assert!(
        !teams::lock_member_team_shared(&mut conn, guest, tree.soprano_one)
            .await
            .unwrap()
    );
    assert!(
        teams::lock_member_team(&mut conn, guest, tree.soprano_one)
            .await
            .unwrap()
            .is_none()
    );
    assert!(teams::teams_of(&mut conn, guest).await.unwrap().is_empty());
}

#[sqlx::test]
async fn a_guest_row_without_a_guest_session_is_no_member(pool: PgPool) {
    let id: Uuid = sqlx::query_scalar("INSERT INTO person (kind) VALUES ('guest') RETURNING id")
        .fetch_one(&pool)
        .await
        .unwrap();
    let guest = PersonId::new(id);
    let tree = tree(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    teams::add_member(&mut conn, tree.soprano_one, guest)
        .await
        .unwrap();

    assert!(
        !teams::is_member(&mut conn, guest, tree.soprano_one)
            .await
            .unwrap()
    );
    assert!(teams::teams_of(&mut conn, guest).await.unwrap().is_empty());
}

#[sqlx::test]
async fn guest_is_member_only_of_the_teams_with_its_own_row(pool: PgPool) {
    let guest = insert_guest(&pool).await;
    let tree = tree(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    teams::add_member(&mut conn, tree.soprano_one, guest)
        .await
        .unwrap();

    let answers = member_of(
        &pool,
        guest,
        &[tree.soprano_one, tree.soprano, tree.choir, tree.club],
    )
    .await;

    assert_eq!(answers, [true, false, false, false]);
    assert_eq!(
        teams::teams_of(&mut conn, guest).await.unwrap(),
        vec![
            teams::find_team(&mut conn, tree.soprano_one)
                .await
                .unwrap()
                .unwrap()
        ]
    );
}

#[sqlx::test]
async fn deleted_teams_do_not_count_as_membership(pool: PgPool) {
    let person = insert_person(&pool).await;
    let tree = tree(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    teams::add_member(&mut conn, tree.soprano_one, person)
        .await
        .unwrap();

    teams::delete_team_tree(&mut conn, tree.soprano)
        .await
        .unwrap();

    let answers = member_of(
        &pool,
        person,
        &[tree.soprano_one, tree.soprano, tree.choir, tree.club],
    )
    .await;
    assert_eq!(answers, [false, false, false, false]);
    assert!(teams::teams_of(&mut conn, person).await.unwrap().is_empty());
}

#[sqlx::test]
async fn unknown_team_has_no_members(pool: PgPool) {
    let person = insert_person(&pool).await;
    assert_eq!(
        member_of(&pool, person, &[TeamId::new(Uuid::new_v4())]).await,
        [false]
    );
}

#[sqlx::test]
async fn teams_of_lists_the_teams_with_an_own_row_sorted_by_name_then_id(pool: PgPool) {
    let person = insert_person(&pool).await;
    let tree = tree(&pool).await;
    let twin = insert_team(&pool, "Chor", Some(tree.club)).await;
    let mut conn = pool.acquire().await.unwrap();
    // Der Chor selbst hat keine Zeile, sein gleichnamiger Zwilling schon.
    for team in [tree.soprano_one, tree.alto, tree.club, twin] {
        teams::add_member(&mut conn, team, person).await.unwrap();
    }

    let listed = teams::teams_of(&mut conn, person).await.unwrap();

    let names: Vec<_> = listed.iter().map(|team| team.name.as_str()).collect();
    assert_eq!(names, ["Alt", "Chor", "Sopran 1", "Verein"]);
    assert_eq!(listed[1].id, twin);
}

#[sqlx::test]
async fn a_deleted_intermediate_team_does_not_affect_the_living_team_with_a_row(pool: PgPool) {
    let person = insert_person(&pool).await;
    let tree = tree(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    teams::add_member(&mut conn, tree.soprano_one, person)
        .await
        .unwrap();
    // Nur das Zwischenteam ist gelöscht, das Team mit der Zeile lebt weiter (anders als bei
    // `delete_team_tree`, das den Teilbaum mitnimmt).
    sqlx::query(
        "UPDATE team SET deleted_at = now(), deletion_group_id = gen_random_uuid() WHERE id = $1",
    )
    .bind(tree.soprano.uuid())
    .execute(&pool)
    .await
    .unwrap();

    let answers = member_of(&pool, person, &[tree.soprano_one, tree.choir, tree.club]).await;

    assert_eq!(answers, [true, false, false]);
    let listed = teams::teams_of(&mut conn, person).await.unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, tree.soprano_one);
}

#[sqlx::test]
async fn creates_a_team_below_a_parent(pool: PgPool) {
    let tree = tree(&pool).await;
    let mut conn = pool.acquire().await.unwrap();

    let child = teams::create_team(&mut conn, "Tenor", Some(tree.choir))
        .await
        .unwrap();

    assert_eq!(child.parent_team_id, Some(tree.choir));
    assert_eq!(
        teams::find_team(&mut conn, child.id).await.unwrap(),
        Some(child)
    );
}

#[sqlx::test]
async fn shared_lock_follows_the_membership_rule(pool: PgPool) {
    let person = insert_person(&pool).await;
    let guest = insert_guest(&pool).await;
    let tree = tree(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    teams::add_member(&mut conn, tree.soprano_one, person)
        .await
        .unwrap();
    teams::add_member(&mut conn, tree.soprano_one, guest)
        .await
        .unwrap();

    let mut answers = Vec::new();
    for (who, team) in [
        (person, tree.soprano_one),
        (person, tree.club),
        (person, tree.alto),
        (guest, tree.soprano_one),
        (guest, tree.club),
        (person, TeamId::new(Uuid::new_v4())),
    ] {
        answers.push(
            teams::lock_member_team_shared(&mut conn, who, team)
                .await
                .unwrap(),
        );
    }

    assert_eq!(answers, [true, false, false, true, false, false]);
}

#[sqlx::test]
async fn shared_lock_refuses_a_deleted_team(pool: PgPool) {
    let person = insert_person(&pool).await;
    let tree = tree(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    teams::add_member(&mut conn, tree.choir, person)
        .await
        .unwrap();
    teams::delete_team_tree(&mut conn, tree.choir)
        .await
        .unwrap();

    assert!(
        !teams::lock_member_team_shared(&mut conn, person, tree.choir)
            .await
            .unwrap()
    );
}

#[sqlx::test]
async fn membership_including_deleted_counts_own_rows_of_deleted_teams_without_inheritance(
    pool: PgPool,
) {
    let person = insert_person(&pool).await;
    let guest = insert_guest(&pool).await;
    let tree = tree(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    teams::add_member(&mut conn, tree.soprano_one, person)
        .await
        .unwrap();
    teams::add_member(&mut conn, tree.soprano_one, guest)
        .await
        .unwrap();
    teams::delete_team_tree(&mut conn, tree.club).await.unwrap();

    let mut answers = Vec::new();
    for (who, team) in [
        (person, tree.club),
        (person, tree.soprano_one),
        (person, tree.strings),
        (guest, tree.soprano_one),
        (guest, tree.club),
        (person, TeamId::new(Uuid::new_v4())),
    ] {
        answers.push(
            teams::is_member_including_deleted(&mut conn, who, team)
                .await
                .unwrap(),
        );
    }

    assert_eq!(answers, [false, true, false, true, false, false]);
    assert!(
        !teams::is_member(&mut conn, person, tree.soprano_one)
            .await
            .unwrap()
    );
}

#[sqlx::test]
async fn lock_deleted_team_needs_a_deleted_team_inside_the_retention_period(pool: PgPool) {
    let person = insert_person(&pool).await;
    let outsider = insert_person(&pool).await;
    let tree = tree(&pool).await;
    let mut conn = pool.acquire().await.unwrap();
    teams::add_member(&mut conn, tree.club, person)
        .await
        .unwrap();
    let living = teams::lock_deleted_team(&mut conn, person, tree.club)
        .await
        .unwrap();
    let deleted = teams::delete_team_tree(&mut conn, tree.club).await.unwrap();

    let found = teams::lock_deleted_team(&mut conn, person, tree.club)
        .await
        .unwrap()
        .unwrap();
    let not_member = teams::lock_deleted_team(&mut conn, outsider, tree.club)
        .await
        .unwrap();
    sqlx::query("UPDATE team SET deleted_at = now() - interval '29 days' WHERE id = $1")
        .bind(tree.club.uuid())
        .execute(&mut *conn)
        .await
        .unwrap();
    let at_29 = teams::lock_deleted_team(&mut conn, person, tree.club)
        .await
        .unwrap();
    sqlx::query("UPDATE team SET deleted_at = now() - interval '31 days' WHERE id = $1")
        .bind(tree.club.uuid())
        .execute(&mut *conn)
        .await
        .unwrap();
    let at_31 = teams::lock_deleted_team(&mut conn, person, tree.club)
        .await
        .unwrap();

    assert_eq!(living, None);
    assert_eq!(found.name, "Verein");
    assert_eq!(found.parent_team_id, None);
    assert_eq!(found.deletion_group_id, deleted.group_id);
    assert_eq!(not_member, None);
    assert!(at_29.is_some());
    assert_eq!(at_31, None);
}
