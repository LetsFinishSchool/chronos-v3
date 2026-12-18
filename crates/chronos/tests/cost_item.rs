//! Tabelle `cost_item` (#314) auf SQL-Ebene gegen echtes PostgreSQL.
//! Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und `DATABASE_URL_APP`.

use sqlx::PgPool;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

const CHECK_VIOLATION: &str = "23514";
const INSUFFICIENT_PRIVILEGE: &str = "42501";

async fn insert(
    pool: &PgPool,
    person: Option<Uuid>,
    team: Option<Uuid>,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO cost_item (person_id, team_id, trigger_name, correlation_id, provider, \
         unit, quantity, amount_micro_eur, outcome, occurred_at) \
         VALUES ($1, $2, 'appointment.created', $3, 'mail', 'email', 1, 1500, 'succeeded', now()) \
         RETURNING id",
    )
    .bind(person)
    .bind(team)
    .bind(Uuid::new_v4())
    .fetch_one(pool)
    .await
}

fn sqlstate(error: &sqlx::Error) -> Option<String> {
    error
        .as_database_error()
        .and_then(|e| e.code())
        .map(|c| c.into_owned())
}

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

#[sqlx::test]
async fn attribution_check_accepts_exactly_one_of_person_and_team(pool: PgPool) {
    insert(&pool, Some(Uuid::new_v4()), None).await.unwrap();
    insert(&pool, None, Some(Uuid::new_v4())).await.unwrap();
}

#[sqlx::test]
async fn attribution_check_rejects_both_and_neither(pool: PgPool) {
    let both = insert(&pool, Some(Uuid::new_v4()), Some(Uuid::new_v4()))
        .await
        .unwrap_err();
    let neither = insert(&pool, None, None).await.unwrap_err();
    assert_eq!(sqlstate(&both).as_deref(), Some(CHECK_VIOLATION));
    assert_eq!(sqlstate(&neither).as_deref(), Some(CHECK_VIOLATION));
}

#[sqlx::test]
async fn quantity_and_amount_must_not_be_negative(pool: PgPool) {
    for column in ["quantity", "amount_micro_eur"] {
        let sql = match column {
            "quantity" => "UPDATE cost_item SET quantity = -1",
            _ => "UPDATE cost_item SET amount_micro_eur = -1",
        };
        let id = insert(&pool, Some(Uuid::new_v4()), None).await.unwrap();
        let error = sqlx::query(sql).execute(&pool).await.unwrap_err();
        assert_eq!(sqlstate(&error).as_deref(), Some(CHECK_VIOLATION), "{id}");
        sqlx::query("DELETE FROM cost_item")
            .execute(&pool)
            .await
            .unwrap();
    }
}

#[sqlx::test]
async fn application_user_can_append_and_read_but_not_change_or_delete(pool: PgPool) {
    let app = app_pool_for(&pool).await;
    let id = insert(&app, Some(Uuid::new_v4()), None).await.unwrap();
    let read: i64 = sqlx::query_scalar("SELECT count(*) FROM cost_item WHERE id = $1")
        .bind(id)
        .fetch_one(&app)
        .await
        .unwrap();
    assert_eq!(read, 1);

    let update = sqlx::query("UPDATE cost_item SET amount_micro_eur = 0")
        .execute(&app)
        .await
        .unwrap_err();
    let delete = sqlx::query("DELETE FROM cost_item")
        .execute(&app)
        .await
        .unwrap_err();
    assert_eq!(sqlstate(&update).as_deref(), Some(INSUFFICIENT_PRIVILEGE));
    assert_eq!(sqlstate(&delete).as_deref(), Some(INSUFFICIENT_PRIVILEGE));
}
