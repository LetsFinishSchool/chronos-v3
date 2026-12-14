//! Brücke zwischen `jiff::Timestamp` und `timestamptz` (#240) gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use chronos_core::time::{self, Timestamp, civil};
use sqlx::PgPool;

async fn round_trip(pool: &PgPool, timestamp: Timestamp) -> Timestamp {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS instant (id bigserial PRIMARY KEY, at timestamptz NOT NULL)",
    )
    .execute(pool)
    .await
    .unwrap();
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO instant (at) VALUES ('epoch'::timestamptz \
             + $1 / 1000000 * interval '1 second' + $1 % 1000000 * interval '1 microsecond') \
         RETURNING id",
    )
    .bind(time::micros(timestamp))
    .fetch_one(pool)
    .await
    .unwrap();
    let stored: i64 = sqlx::query_scalar(
        "SELECT (extract(epoch FROM at) * 1000000)::bigint FROM instant WHERE id = $1",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .unwrap();
    time::from_micros(stored).unwrap()
}

#[sqlx::test]
async fn instant_with_microseconds_survives_timestamptz(pool: PgPool) {
    let timestamp = Timestamp::new(1_800_000_000, 123_456_000).unwrap();
    assert_eq!(round_trip(&pool, timestamp).await, timestamp);
}

#[sqlx::test]
async fn instants_around_the_epoch_and_the_range_survive_timestamptz(pool: PgPool) {
    for (seconds, nanos) in [
        (0, 1_000),
        (-1, 999_999_000),
        (-62_135_596_800, 0),
        (253_402_207_199, 999_999_000),
    ] {
        let timestamp = Timestamp::new(seconds, nanos).unwrap();
        assert_eq!(round_trip(&pool, timestamp).await, timestamp);
    }
}

#[sqlx::test]
async fn resolved_local_time_survives_timestamptz(pool: PgPool) {
    let berlin = time::zone("Europe/Berlin").unwrap();
    let local = civil::date(2027, 3, 28).at(2, 30, 0, 123_456_000);
    let timestamp = time::resolve_local(local, &berlin).unwrap();
    assert_eq!(timestamp.to_string(), "2027-03-28T01:30:00.123456Z");
    assert_eq!(round_trip(&pool, timestamp).await, timestamp);
}
