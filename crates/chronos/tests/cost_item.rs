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

mod recorder {
    use chronos_core::costs::{Attribution, CostItem, CostRecorder, MicroEur, Outcome};
    use chronos_core::{ActorKind, Environment, Frame, Run};
    use chronos_domain as _;
    use serde_json::json;
    use sqlx::PgPool;
    use uuid::Uuid;

    fn item(attribution: Attribution, outcome: Outcome, micro_eur: i64) -> CostItem {
        CostItem {
            attribution,
            trigger_name: "appointment.created".to_owned(),
            correlation_id: Uuid::new_v4(),
            provider: "mail".to_owned(),
            unit: "email".to_owned(),
            quantity: 3,
            amount: MicroEur::new(micro_eur).unwrap(),
            outcome,
        }
    }

    async fn count(pool: &PgPool) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM cost_item")
            .fetch_one(pool)
            .await
            .unwrap()
    }

    #[sqlx::test]
    async fn stores_items_for_person_and_for_team(pool: PgPool) {
        let frame = Frame::new(pool.clone(), Environment::Test);
        let person = frame.test_actor(ActorKind::Person).await.unwrap();
        let team = Uuid::new_v4();
        let recorder = CostRecorder::new(pool.clone());

        let for_person = recorder
            .record(&item(
                Attribution::Person(person.id()),
                Outcome::Succeeded,
                1500,
            ))
            .await
            .unwrap();
        let for_team = recorder
            .record(&item(Attribution::Team(team), Outcome::Succeeded, 2500))
            .await
            .unwrap();

        let stored: (Option<Uuid>, Option<Uuid>, String, i64, i64, String) = sqlx::query_as(
            "SELECT person_id, team_id, provider, quantity, amount_micro_eur, outcome \
             FROM cost_item WHERE id = $1",
        )
        .bind(for_person.uuid())
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(
            stored,
            (
                Some(person.id().uuid()),
                None,
                "mail".to_owned(),
                3,
                1500,
                "succeeded".to_owned()
            )
        );
        let team_row: (Option<Uuid>, Option<Uuid>) =
            sqlx::query_as("SELECT person_id, team_id FROM cost_item WHERE id = $1")
                .bind(for_team.uuid())
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(team_row, (None, Some(team)));
    }

    #[sqlx::test]
    async fn stores_a_failed_but_billed_call_with_its_amount(pool: PgPool) {
        let recorder = CostRecorder::new(pool.clone());
        let id = recorder
            .record(&item(
                Attribution::Team(Uuid::new_v4()),
                Outcome::Failed,
                40_000,
            ))
            .await
            .unwrap();
        let stored: (String, i64) =
            sqlx::query_as("SELECT outcome, amount_micro_eur FROM cost_item WHERE id = $1")
                .bind(id.uuid())
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(stored, ("failed".to_owned(), 40_000));
    }

    #[sqlx::test]
    async fn rejects_a_quantity_beyond_the_column_range(pool: PgPool) {
        let recorder = CostRecorder::new(pool.clone());
        let mut huge = item(Attribution::Team(Uuid::new_v4()), Outcome::Succeeded, 1);
        huge.quantity = u64::MAX;
        assert!(recorder.record(&huge).await.is_err());
        assert_eq!(count(&pool).await, 0);
    }

    #[sqlx::test]
    async fn item_survives_a_rollback_of_the_surrounding_transaction(pool: PgPool) {
        let recorder = CostRecorder::new(pool.clone());
        let mut tx = pool.begin().await.unwrap();
        sqlx::query("INSERT INTO team (name) VALUES ('Rollback')")
            .execute(&mut *tx)
            .await
            .unwrap();

        recorder
            .record(&item(
                Attribution::Team(Uuid::new_v4()),
                Outcome::Succeeded,
                1500,
            ))
            .await
            .unwrap();
        tx.rollback().await.unwrap();

        assert_eq!(count(&pool).await, 1);
        let teams: i64 = sqlx::query_scalar("SELECT count(*) FROM team")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(teams, 0);
    }

    #[sqlx::test]
    async fn purging_a_team_keeps_its_items(pool: PgPool) {
        let frame = Frame::new(pool.clone(), Environment::Test);
        let team: Uuid = sqlx::query_scalar(
            "INSERT INTO team (name, deleted_at, deletion_group_id) \
             VALUES ('Alt', now() - interval '31 days', gen_random_uuid()) RETURNING id",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        CostRecorder::new(pool.clone())
            .record(&item(Attribution::Team(team), Outcome::Succeeded, 1500))
            .await
            .unwrap();

        let result = frame
            .execute(
                &frame.rule_principal(),
                "team.purge_expired",
                json!({}),
                Uuid::new_v4(),
                Run::Apply,
            )
            .await
            .unwrap()
            .result;

        assert_eq!(result["purged_teams"], 1);
        let remaining: i64 =
            sqlx::query_scalar("SELECT count(*) FROM cost_item WHERE team_id = $1")
                .bind(team)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(remaining, 1);
    }
}
