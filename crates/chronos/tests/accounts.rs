//! Kontenzuordnung per Keycloak-Kennung (#156) gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use chronos_core::accounts::find_or_create_by_subject;
use sqlx::PgPool;

async fn person_count(pool: &PgPool, subject: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM person WHERE oidc_subject = $1")
        .bind(subject)
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test]
async fn creates_a_person_on_first_login(pool: PgPool) {
    let mut conn = pool.acquire().await.unwrap();
    find_or_create_by_subject(&mut conn, "kc-1", None)
        .await
        .unwrap();

    let kind: String = sqlx::query_scalar("SELECT kind FROM person WHERE oidc_subject = 'kc-1'")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(kind, "person");
}

#[sqlx::test]
async fn returns_the_same_person_for_the_same_subject(pool: PgPool) {
    let mut conn = pool.acquire().await.unwrap();
    let first = find_or_create_by_subject(&mut conn, "kc-1", None)
        .await
        .unwrap();
    let second = find_or_create_by_subject(&mut conn, "kc-1", None)
        .await
        .unwrap();
    let other = find_or_create_by_subject(&mut conn, "kc-2", None)
        .await
        .unwrap();

    assert_eq!(first, second);
    assert_ne!(first, other);
    assert_eq!(person_count(&pool, "kc-1").await, 1);
}

#[sqlx::test]
async fn parallel_first_logins_create_exactly_one_person(pool: PgPool) {
    for round in 0..20 {
        let subject = format!("kc-race-{round}");
        let mut handles = Vec::new();
        for _ in 0..4 {
            let pool = pool.clone();
            let subject = subject.clone();
            handles.push(tokio::spawn(async move {
                let mut conn = pool.acquire().await.unwrap();
                find_or_create_by_subject(&mut conn, &subject, None)
                    .await
                    .unwrap()
            }));
        }
        let mut ids = Vec::new();
        for handle in handles {
            ids.push(handle.await.unwrap());
        }
        assert!(ids.windows(2).all(|pair| pair[0] == pair[1]));
        assert_eq!(person_count(&pool, &subject).await, 1);
    }
}

async fn display_name(pool: &PgPool, subject: &str) -> Option<String> {
    sqlx::query_scalar("SELECT display_name FROM person WHERE oidc_subject = $1")
        .bind(subject)
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test]
async fn first_login_stores_the_display_name(pool: PgPool) {
    let mut conn = pool.acquire().await.unwrap();
    find_or_create_by_subject(&mut conn, "kc-1", Some("Ada Lovelace"))
        .await
        .unwrap();
    find_or_create_by_subject(&mut conn, "kc-2", None)
        .await
        .unwrap();

    assert_eq!(
        display_name(&pool, "kc-1").await.as_deref(),
        Some("Ada Lovelace")
    );
    assert_eq!(display_name(&pool, "kc-2").await, None);
}

#[sqlx::test]
async fn a_later_login_never_overwrites_an_existing_name(pool: PgPool) {
    let mut conn = pool.acquire().await.unwrap();
    let first = find_or_create_by_subject(&mut conn, "kc-1", Some("Ada"))
        .await
        .unwrap();
    let second = find_or_create_by_subject(&mut conn, "kc-1", Some("Augusta"))
        .await
        .unwrap();
    find_or_create_by_subject(&mut conn, "kc-1", None)
        .await
        .unwrap();

    assert_eq!(first, second);
    assert_eq!(display_name(&pool, "kc-1").await.as_deref(), Some("Ada"));
}

#[sqlx::test]
async fn an_account_without_a_name_gets_it_at_the_next_login(pool: PgPool) {
    let mut conn = pool.acquire().await.unwrap();
    find_or_create_by_subject(&mut conn, "kc-1", None)
        .await
        .unwrap();
    assert_eq!(display_name(&pool, "kc-1").await, None);

    find_or_create_by_subject(&mut conn, "kc-1", Some("Ada"))
        .await
        .unwrap();
    find_or_create_by_subject(&mut conn, "kc-1", Some("Augusta"))
        .await
        .unwrap();

    assert_eq!(display_name(&pool, "kc-1").await.as_deref(), Some("Ada"));
}

#[sqlx::test]
async fn parallel_first_logins_with_names_leave_one_person_and_one_name(pool: PgPool) {
    for round in 0..20 {
        let subject = format!("kc-name-race-{round}");
        let mut handles = Vec::new();
        for attempt in 0..4 {
            let pool = pool.clone();
            let subject = subject.clone();
            handles.push(tokio::spawn(async move {
                let mut conn = pool.acquire().await.unwrap();
                find_or_create_by_subject(&mut conn, &subject, Some(&format!("Name {attempt}")))
                    .await
                    .unwrap()
            }));
        }
        let mut ids = Vec::new();
        for handle in handles {
            ids.push(handle.await.unwrap());
        }
        assert!(ids.windows(2).all(|pair| pair[0] == pair[1]));
        assert_eq!(person_count(&pool, &subject).await, 1);
        let name = display_name(&pool, &subject).await.unwrap();
        assert!(name.starts_with("Name "));
    }
}
