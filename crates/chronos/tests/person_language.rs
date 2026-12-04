//! Spalte `person.language` (#150) gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use sqlx::PgPool;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

async fn app_pool_for(migrate_pool: &PgPool) -> PgPool {
    let app_url = std::env::var("DATABASE_URL_APP").expect("DATABASE_URL_APP is set");
    let database = migrate_pool
        .connect_options()
        .get_database()
        .unwrap()
        .to_owned();
    let options: PgConnectOptions = app_url.parse().expect("DATABASE_URL_APP is valid");
    PgPoolOptions::new()
        .max_connections(2)
        .connect_with(options.database(&database))
        .await
        .expect("application user connects")
}

async fn language_of(pool: &PgPool, person: Uuid) -> Option<String> {
    sqlx::query_scalar("SELECT language FROM person WHERE id = $1")
        .bind(person)
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test]
async fn person_without_and_with_language(pool: PgPool) {
    let without: Uuid =
        sqlx::query_scalar("INSERT INTO person (kind) VALUES ('person') RETURNING id")
            .fetch_one(&pool)
            .await
            .unwrap();
    let with: Uuid = sqlx::query_scalar(
        "INSERT INTO person (kind, language) VALUES ('person', 'en') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    assert_eq!(language_of(&pool, without).await, None);
    assert_eq!(language_of(&pool, with).await.as_deref(), Some("en"));
}

#[sqlx::test]
async fn application_user_reads_and_writes_the_language(pool: PgPool) {
    let app = app_pool_for(&pool).await;
    let person: Uuid = sqlx::query_scalar(
        "INSERT INTO person (kind, language) VALUES ('person', 'de') RETURNING id",
    )
    .fetch_one(&app)
    .await
    .unwrap();

    sqlx::query("UPDATE person SET language = 'en' WHERE id = $1")
        .bind(person)
        .execute(&app)
        .await
        .unwrap();
    assert_eq!(language_of(&app, person).await.as_deref(), Some("en"));

    sqlx::query("UPDATE person SET language = NULL WHERE id = $1")
        .bind(person)
        .execute(&app)
        .await
        .unwrap();
    assert_eq!(language_of(&app, person).await, None);
}
