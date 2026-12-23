//! Sitzungsspeicher (#156) gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use chronos_core::accounts::find_or_create_by_subject;
use chronos_core::session::{
    KEY_LEN, LAST_SEEN_RESOLUTION, REFRESH_INTERVAL, SessionKeys, SessionStore, SessionToken,
};
use chronos_core::{ActorKind, PersonId};
use sqlx::PgPool;

const DAY: Duration = Duration::from_secs(24 * 60 * 60);

fn start() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(1_800_000_000)
}

fn keys(current: &str, ids: &[&str]) -> SessionKeys {
    SessionKeys::new(
        current,
        ids.iter()
            .enumerate()
            .map(|(i, id)| ((*id).to_owned(), [i as u8 + 1; KEY_LEN])),
    )
    .unwrap()
}

fn store(pool: &PgPool) -> SessionStore {
    SessionStore::new(pool.clone(), keys("k1", &["k1"]))
}

async fn person(pool: &PgPool, subject: &str) -> PersonId {
    let mut conn = pool.acquire().await.unwrap();
    find_or_create_by_subject(&mut conn, subject, None)
        .await
        .unwrap()
}

async fn session_count(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM session")
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn last_seen(pool: &PgPool) -> SystemTime {
    let micros: i64 = sqlx::query_scalar(
        "SELECT (extract(epoch FROM last_seen_at) * 1000000)::bigint FROM session",
    )
    .fetch_one(pool)
    .await
    .unwrap();
    UNIX_EPOCH + Duration::from_micros(micros as u64)
}

#[sqlx::test]
async fn database_holds_neither_token_nor_refresh_token_in_plain(pool: PgPool) {
    let store = store(&pool);
    let owner = person(&pool, "kc-1").await;
    let token = store
        .create(owner, Some("sid-1"), "refresh-secret-value", None, start())
        .await
        .unwrap();

    let (hash, ciphertext): (Vec<u8>, Vec<u8>) =
        sqlx::query_as("SELECT token_hash, refresh_token_ciphertext FROM session")
            .fetch_one(&pool)
            .await
            .unwrap();
    let contains = |haystack: &[u8], needle: &str| {
        haystack
            .windows(needle.len())
            .any(|window| window == needle.as_bytes())
    };
    assert_eq!(hash.len(), 32);
    assert!(!contains(&hash, token.as_str()));
    assert!(!contains(&ciphertext, "refresh-secret-value"));

    let dump: String = sqlx::query_scalar("SELECT session::text FROM session")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(!dump.contains(token.as_str()));
    assert!(!dump.contains("refresh-secret-value"));
}

#[sqlx::test]
async fn resolve_returns_the_principal_of_the_person(pool: PgPool) {
    let store = store(&pool);
    let owner = person(&pool, "kc-1").await;
    let token = store.create(owner, None, "r", None, start()).await.unwrap();

    let principal = store.resolve(&token, start()).await.unwrap().unwrap();
    assert_eq!(principal.id(), owner);
    assert_eq!(principal.kind(), ActorKind::Person);
}

#[sqlx::test]
async fn resolve_refuses_unknown_ended_and_idle_sessions(pool: PgPool) {
    let store = store(&pool);
    let owner = person(&pool, "kc-1").await;

    let unknown = SessionToken::from_cookie_value("nope");
    assert!(store.resolve(&unknown, start()).await.unwrap().is_none());

    let ended = store.create(owner, None, "r", None, start()).await.unwrap();
    store.end(&ended).await.unwrap();
    assert!(store.resolve(&ended, start()).await.unwrap().is_none());

    let idle = store.create(owner, None, "r", None, start()).await.unwrap();
    let after_idle = start() + 31 * DAY;
    assert!(store.resolve(&idle, after_idle).await.unwrap().is_none());

    let almost = store.create(owner, None, "r", None, start()).await.unwrap();
    assert!(
        store
            .resolve(&almost, start() + 29 * DAY)
            .await
            .unwrap()
            .is_some()
    );
}

#[sqlx::test]
async fn idle_timeout_slides_with_use(pool: PgPool) {
    let store = store(&pool);
    let owner = person(&pool, "kc-1").await;
    let token = store.create(owner, None, "r", None, start()).await.unwrap();

    for day in [20, 40, 60] {
        let at = start() + day * DAY;
        assert!(
            store.resolve(&token, at).await.unwrap().is_some(),
            "day {day}"
        );
    }
}

#[sqlx::test]
async fn resolve_writes_last_seen_at_at_most_once_per_hour(pool: PgPool) {
    let store = store(&pool);
    let owner = person(&pool, "kc-1").await;
    let token = store.create(owner, None, "r", None, start()).await.unwrap();

    let soon = start() + LAST_SEEN_RESOLUTION / 2;
    store.resolve(&token, soon).await.unwrap().unwrap();
    assert_eq!(last_seen(&pool).await, start());

    let later = start() + LAST_SEEN_RESOLUTION + Duration::from_secs(1);
    store.resolve(&token, later).await.unwrap().unwrap();
    assert_eq!(last_seen(&pool).await, later);
}

#[sqlx::test]
async fn end_by_oidc_session_ends_only_matching_sessions_and_is_idempotent(pool: PgPool) {
    let store = store(&pool);
    let a = person(&pool, "kc-a").await;
    let b = person(&pool, "kc-b").await;
    let first = store
        .create(a, Some("sid-1"), "r", None, start())
        .await
        .unwrap();
    let second = store
        .create(a, Some("sid-1"), "r", None, start())
        .await
        .unwrap();
    let other_sid = store
        .create(a, Some("sid-2"), "r", None, start())
        .await
        .unwrap();
    let other_person = store
        .create(b, Some("sid-3"), "r", None, start())
        .await
        .unwrap();
    let without_sid = store.create(b, None, "r", None, start()).await.unwrap();

    assert_eq!(store.end_by_oidc_session("sid-1").await.unwrap(), 2);
    assert_eq!(store.end_by_oidc_session("sid-1").await.unwrap(), 0);

    assert!(store.resolve(&first, start()).await.unwrap().is_none());
    assert!(store.resolve(&second, start()).await.unwrap().is_none());
    for alive in [&other_sid, &other_person, &without_sid] {
        assert!(store.resolve(alive, start()).await.unwrap().is_some());
    }
}

#[sqlx::test]
async fn end_by_subject_ends_all_sessions_of_that_person_and_is_idempotent(pool: PgPool) {
    let store = store(&pool);
    let a = person(&pool, "kc-a").await;
    let b = person(&pool, "kc-b").await;
    let a1 = store
        .create(a, Some("s1"), "r", None, start())
        .await
        .unwrap();
    let a2 = store.create(a, None, "r", None, start()).await.unwrap();
    let b1 = store
        .create(b, Some("s3"), "r", None, start())
        .await
        .unwrap();

    assert_eq!(store.end_by_subject("kc-a").await.unwrap(), 2);
    assert_eq!(store.end_by_subject("kc-a").await.unwrap(), 0);
    assert_eq!(store.end_by_subject("kc-unknown").await.unwrap(), 0);

    assert!(store.resolve(&a1, start()).await.unwrap().is_none());
    assert!(store.resolve(&a2, start()).await.unwrap().is_none());
    assert!(store.resolve(&b1, start()).await.unwrap().is_some());
}

#[sqlx::test]
async fn delete_expired_removes_only_idle_sessions(pool: PgPool) {
    let store = store(&pool);
    let owner = person(&pool, "kc-1").await;
    store.create(owner, None, "r", None, start()).await.unwrap();
    let fresh = store
        .create(owner, None, "r", None, start() + 20 * DAY)
        .await
        .unwrap();

    assert_eq!(store.delete_expired(start() + 31 * DAY).await.unwrap(), 1);
    assert_eq!(session_count(&pool).await, 1);
    assert!(
        store
            .resolve(&fresh, start() + 31 * DAY)
            .await
            .unwrap()
            .is_some()
    );
}

#[sqlx::test]
async fn refresh_token_is_encrypted_and_rotation_keeps_old_rows_readable(pool: PgPool) {
    let owner = person(&pool, "kc-1").await;
    let old_store = SessionStore::new(pool.clone(), keys("k1", &["k1"]));
    old_store
        .create(owner, None, "old-refresh", None, start())
        .await
        .unwrap();

    let rotated = SessionStore::new(pool.clone(), keys("k2", &["k1", "k2"]));
    let due = start() + REFRESH_INTERVAL;
    let claim = rotated.claim_due_for_refresh(due).await.unwrap().unwrap();
    assert_eq!(claim.refresh_token().unwrap(), "old-refresh");
    claim
        .store_refreshed("new-refresh", None, due + REFRESH_INTERVAL)
        .await
        .unwrap();

    let key_id: String = sqlx::query_scalar("SELECT key_id FROM session")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(key_id, "k2");
    let claim = rotated
        .claim_due_for_refresh(due + REFRESH_INTERVAL)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(claim.refresh_token().unwrap(), "new-refresh");
}

#[sqlx::test]
async fn tampered_ciphertext_is_rejected(pool: PgPool) {
    let store = store(&pool);
    let owner = person(&pool, "kc-1").await;
    store
        .create(owner, None, "refresh", None, start())
        .await
        .unwrap();
    sqlx::query(
        "UPDATE session SET refresh_token_ciphertext = set_byte(refresh_token_ciphertext, 0, \
         get_byte(refresh_token_ciphertext, 0) # 1)",
    )
    .execute(&pool)
    .await
    .unwrap();

    let claim = store
        .claim_due_for_refresh(start() + REFRESH_INTERVAL)
        .await
        .unwrap()
        .unwrap();
    assert!(claim.refresh_token().is_err());
}

#[sqlx::test]
async fn ciphertext_copied_to_another_session_is_rejected(pool: PgPool) {
    let store = store(&pool);
    let owner = person(&pool, "kc-1").await;
    store
        .create(owner, None, "refresh-a", None, start())
        .await
        .unwrap();
    store
        .create(
            owner,
            None,
            "refresh-b",
            None,
            start() + Duration::from_secs(1),
        )
        .await
        .unwrap();
    sqlx::query(
        "UPDATE session SET refresh_token_ciphertext = (SELECT refresh_token_ciphertext \
         FROM session ORDER BY created_at LIMIT 1), refresh_token_nonce = (SELECT \
         refresh_token_nonce FROM session ORDER BY created_at LIMIT 1) \
         WHERE created_at > (SELECT min(created_at) FROM session)",
    )
    .execute(&pool)
    .await
    .unwrap();

    let _first = store
        .claim_due_for_refresh(start() + 2 * REFRESH_INTERVAL)
        .await
        .unwrap()
        .unwrap();
    let second = store
        .claim_due_for_refresh(start() + 2 * REFRESH_INTERVAL)
        .await
        .unwrap()
        .unwrap();
    assert!(second.refresh_token().is_err());
}

#[sqlx::test]
async fn two_connections_never_claim_the_same_session(pool: PgPool) {
    let store = store(&pool);
    let owner = person(&pool, "kc-1").await;
    store
        .create(owner, Some("s1"), "r1", None, start())
        .await
        .unwrap();
    store
        .create(owner, Some("s2"), "r2", None, start())
        .await
        .unwrap();
    let due = start() + REFRESH_INTERVAL;

    let first = store.claim_due_for_refresh(due).await.unwrap().unwrap();
    let second = store.claim_due_for_refresh(due).await.unwrap().unwrap();
    assert_ne!(first.oidc_session_id(), second.oidc_session_id());
    assert!(store.claim_due_for_refresh(due).await.unwrap().is_none());

    drop(first);
    let again = store.claim_due_for_refresh(due).await.unwrap().unwrap();
    assert!(again.oidc_session_id().is_some());
}

#[sqlx::test]
async fn claims_come_in_order_of_next_refresh_at_and_skip_expired_and_not_due(pool: PgPool) {
    let store = store(&pool);
    let owner = person(&pool, "kc-1").await;
    store
        .create(
            owner,
            Some("late"),
            "r",
            None,
            start() + 2 * Duration::from_secs(60),
        )
        .await
        .unwrap();
    store
        .create(owner, Some("early"), "r", None, start())
        .await
        .unwrap();
    store
        .create(owner, Some("expired"), "r", None, start() - 40 * DAY)
        .await
        .unwrap();
    store
        .create(owner, Some("later"), "r", None, start() + 10 * DAY)
        .await
        .unwrap();

    let now = start() + 7 * Duration::from_secs(60 * 60);
    let first = store.claim_due_for_refresh(now).await.unwrap().unwrap();
    assert_eq!(first.oidc_session_id(), Some("early"));
    first
        .store_refreshed("r", None, now + REFRESH_INTERVAL)
        .await
        .unwrap();
    let second = store.claim_due_for_refresh(now).await.unwrap().unwrap();
    assert_eq!(second.oidc_session_id(), Some("late"));
    second
        .store_refreshed("r", None, now + REFRESH_INTERVAL)
        .await
        .unwrap();

    assert!(store.claim_due_for_refresh(now).await.unwrap().is_none());
}

#[sqlx::test]
async fn mark_failed_sets_failed_since_only_on_the_first_failure(pool: PgPool) {
    let store = store(&pool);
    let owner = person(&pool, "kc-1").await;
    store.create(owner, None, "r", None, start()).await.unwrap();
    let first_failure = start() + REFRESH_INTERVAL;
    let retry = first_failure + Duration::from_secs(5 * 60);

    let claim = store
        .claim_due_for_refresh(first_failure)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(claim.refresh_failed_since(), None);
    claim.mark_failed(first_failure, retry).await.unwrap();

    assert!(
        store
            .claim_due_for_refresh(first_failure)
            .await
            .unwrap()
            .is_none()
    );
    let claim = store.claim_due_for_refresh(retry).await.unwrap().unwrap();
    assert_eq!(claim.refresh_failed_since(), Some(first_failure));
    claim
        .mark_failed(retry, retry + REFRESH_INTERVAL)
        .await
        .unwrap();

    let claim = store
        .claim_due_for_refresh(retry + REFRESH_INTERVAL)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(claim.refresh_failed_since(), Some(first_failure));
    claim
        .store_refreshed("r2", None, retry + 2 * REFRESH_INTERVAL)
        .await
        .unwrap();

    let claim = store
        .claim_due_for_refresh(retry + 2 * REFRESH_INTERVAL)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(claim.refresh_failed_since(), None);
}

#[sqlx::test]
async fn claim_end_removes_the_session(pool: PgPool) {
    let store = store(&pool);
    let owner = person(&pool, "kc-1").await;
    let token = store.create(owner, None, "r", None, start()).await.unwrap();

    let claim = store
        .claim_due_for_refresh(start() + REFRESH_INTERVAL)
        .await
        .unwrap()
        .unwrap();
    claim.end().await.unwrap();
    assert!(store.resolve(&token, start()).await.unwrap().is_none());
    assert_eq!(session_count(&pool).await, 0);
}

#[sqlx::test]
async fn sign_in_creates_the_person_once_and_a_session_each_time(pool: PgPool) {
    let store = store(&pool);

    let first = store
        .sign_in(
            "kc-1",
            None,
            false,
            Some("sid-1"),
            "refresh-1",
            None,
            start(),
        )
        .await
        .unwrap();
    let second = store
        .sign_in(
            "kc-1",
            None,
            false,
            Some("sid-2"),
            "refresh-2",
            None,
            start(),
        )
        .await
        .unwrap();

    assert_ne!(first, second);
    let persons: i64 =
        sqlx::query_scalar("SELECT count(*) FROM person WHERE oidc_subject = 'kc-1'")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(persons, 1);
    assert_eq!(session_count(&pool).await, 2);
    let a = store.resolve(&first, start()).await.unwrap().unwrap();
    let b = store.resolve(&second, start()).await.unwrap().unwrap();
    assert_eq!(a.id(), b.id());
}

#[sqlx::test]
async fn operator_flag_survives_lookup_and_is_set_per_session(pool: PgPool) {
    let store = store(&pool);

    let operator = store
        .sign_in("kc-1", None, true, None, "r", None, start())
        .await
        .unwrap();
    let plain = store
        .sign_in("kc-1", None, false, None, "r", None, start())
        .await
        .unwrap();

    let operator = store.resolve(&operator, start()).await.unwrap().unwrap();
    let plain = store.resolve(&plain, start()).await.unwrap().unwrap();
    assert!(operator.is_operator());
    assert!(!plain.is_operator());
    assert_eq!(operator.id(), plain.id());
}

#[sqlx::test]
async fn set_operator_on_a_claim_takes_effect_with_the_stored_refresh(pool: PgPool) {
    let store = store(&pool);
    let token = store
        .sign_in("kc-1", None, true, None, "r", None, start())
        .await
        .unwrap();
    let due = start() + REFRESH_INTERVAL;

    let mut claim = store.claim_due_for_refresh(due).await.unwrap().unwrap();
    claim.set_operator(false).await.unwrap();
    claim
        .store_refreshed("r2", None, due + REFRESH_INTERVAL)
        .await
        .unwrap();

    let principal = store.resolve(&token, due).await.unwrap().unwrap();
    assert!(!principal.is_operator());
}

#[sqlx::test]
async fn a_dropped_claim_keeps_the_operator_flag(pool: PgPool) {
    let store = store(&pool);
    let token = store
        .sign_in("kc-1", None, true, None, "r", None, start())
        .await
        .unwrap();
    let due = start() + REFRESH_INTERVAL;

    let mut claim = store.claim_due_for_refresh(due).await.unwrap().unwrap();
    claim.set_operator(false).await.unwrap();
    drop(claim);

    assert!(
        store
            .resolve(&token, due)
            .await
            .unwrap()
            .unwrap()
            .is_operator()
    );
}

async fn stored_id_token_key(pool: &PgPool) -> String {
    sqlx::query_scalar("SELECT key_id FROM session")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test]
async fn id_token_is_stored_encrypted_and_readable(pool: PgPool) {
    let store = store(&pool);
    let token = store
        .sign_in(
            "kc-1",
            None,
            false,
            None,
            "r",
            Some("id-token-value"),
            start(),
        )
        .await
        .unwrap();

    assert_eq!(
        store.id_token(&token).await.unwrap().as_deref(),
        Some("id-token-value")
    );
    let ciphertext: Vec<u8> = sqlx::query_scalar("SELECT id_token_ciphertext FROM session")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(
        !ciphertext
            .windows(b"id-token-value".len())
            .any(|window| window == b"id-token-value")
    );
}

#[sqlx::test]
async fn session_without_id_token_works_unchanged(pool: PgPool) {
    let store = store(&pool);
    let owner = person(&pool, "kc-1").await;
    let token = store.create(owner, None, "r", None, start()).await.unwrap();

    assert_eq!(store.id_token(&token).await.unwrap(), None);
    assert!(store.resolve(&token, start()).await.unwrap().is_some());
    let unknown = SessionToken::from_cookie_value("unknown");
    assert_eq!(store.id_token(&unknown).await.unwrap(), None);

    let due = start() + REFRESH_INTERVAL;
    let claim = store.claim_due_for_refresh(due).await.unwrap().unwrap();
    assert_eq!(claim.id_token().unwrap(), None);
    claim
        .store_refreshed("r2", None, due + REFRESH_INTERVAL)
        .await
        .unwrap();
    assert_eq!(store.id_token(&token).await.unwrap(), None);
}

#[sqlx::test]
async fn refresh_replaces_the_id_token_only_when_one_is_given(pool: PgPool) {
    let store = store(&pool);
    let token = store
        .sign_in("kc-1", None, false, None, "r", Some("id-1"), start())
        .await
        .unwrap();
    let mut due = start() + REFRESH_INTERVAL;

    let claim = store.claim_due_for_refresh(due).await.unwrap().unwrap();
    claim
        .store_refreshed("r2", Some("id-2"), due + REFRESH_INTERVAL)
        .await
        .unwrap();
    assert_eq!(
        store.id_token(&token).await.unwrap().as_deref(),
        Some("id-2")
    );

    due += REFRESH_INTERVAL;
    let claim = store.claim_due_for_refresh(due).await.unwrap().unwrap();
    assert_eq!(claim.id_token().unwrap().as_deref(), Some("id-2"));
    claim
        .store_refreshed("r3", None, due + REFRESH_INTERVAL)
        .await
        .unwrap();
    assert_eq!(
        store.id_token(&token).await.unwrap().as_deref(),
        Some("id-2")
    );
}

#[sqlx::test]
async fn key_rotation_reencrypts_the_id_token_with_the_refresh_token(pool: PgPool) {
    let old_store = SessionStore::new(pool.clone(), keys("k1", &["k1"]));
    let token = old_store
        .sign_in("kc-1", None, false, None, "r", Some("id-1"), start())
        .await
        .unwrap();
    assert_eq!(stored_id_token_key(&pool).await, "k1");

    let rotated = SessionStore::new(pool.clone(), keys("k2", &["k1", "k2"]));
    let due = start() + REFRESH_INTERVAL;
    let claim = rotated.claim_due_for_refresh(due).await.unwrap().unwrap();
    claim
        .store_refreshed("r2", None, due + REFRESH_INTERVAL)
        .await
        .unwrap();

    assert_eq!(stored_id_token_key(&pool).await, "k2");
    assert_eq!(
        rotated.id_token(&token).await.unwrap().as_deref(),
        Some("id-1")
    );
    // Ohne den alten Schlüssel wäre es nicht mehr lesbar: es liegt wirklich unter k2.
    let only_new = SessionStore::new(
        pool.clone(),
        SessionKeys::new("k2", [("k2".to_owned(), [2; KEY_LEN])]).unwrap(),
    );
    assert_eq!(
        only_new.id_token(&token).await.unwrap().as_deref(),
        Some("id-1")
    );
}

#[sqlx::test]
async fn id_token_ciphertext_of_another_session_is_rejected(pool: PgPool) {
    let store = store(&pool);
    let a = store
        .sign_in("kc-1", None, false, None, "r", Some("id-a"), start())
        .await
        .unwrap();
    let b = store
        .sign_in("kc-2", None, false, None, "r", Some("id-b"), start())
        .await
        .unwrap();
    sqlx::query(
        "UPDATE session SET \
             id_token_ciphertext = (SELECT s.id_token_ciphertext FROM session s \
                 JOIN person p ON p.id = s.person_id WHERE p.oidc_subject = 'kc-1'), \
             id_token_nonce = (SELECT s.id_token_nonce FROM session s \
                 JOIN person p ON p.id = s.person_id WHERE p.oidc_subject = 'kc-1') \
         WHERE person_id = (SELECT id FROM person WHERE oidc_subject = 'kc-2')",
    )
    .execute(&pool)
    .await
    .unwrap();

    assert!(store.id_token(&b).await.is_err());
    assert_eq!(store.id_token(&a).await.unwrap().as_deref(), Some("id-a"));
}

#[sqlx::test]
async fn id_token_columns_are_set_together_with_a_valid_nonce(pool: PgPool) {
    let store = store(&pool);
    let owner = person(&pool, "kc-1").await;
    store.create(owner, None, "r", None, start()).await.unwrap();

    for update in [
        "UPDATE session SET id_token_ciphertext = '\\x01'",
        "UPDATE session SET id_token_nonce = '\\x000000000000000000000000'",
        "UPDATE session SET id_token_ciphertext = '\\x01', id_token_nonce = '\\x0102'",
    ] {
        assert!(
            sqlx::query(update).execute(&pool).await.is_err(),
            "{update}"
        );
    }
}
