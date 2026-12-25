//! `insert_message`, `find_message` und `list_messages_of_appointment` (#138) gegen echtes
//! PostgreSQL. Voraussetzung: `docker compose up --wait` sowie `DATABASE_URL` und
//! `DATABASE_URL_APP`.

use chronos_core::PersonId;
use chronos_core::time::Timestamp;
use chronos_domain::appointments::{
    AppointmentId, AppointmentKind, DEFAULT_TIME_ZONE, NewAppointment, insert_appointment,
};
use chronos_domain::messages::{
    Message, MessageCursor, MessageId, MessageKind, NewMessage, find_message, insert_message,
    list_messages_of_appointment,
};
use chronos_domain::teams::create_team;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

async fn appointment(pool: &PgPool) -> AppointmentId {
    let mut connection = pool.acquire().await.unwrap();
    let team = create_team(&mut connection, "Jugendchor", None)
        .await
        .unwrap();
    insert_appointment(
        &mut connection,
        &NewAppointment {
            team_id: team.id,
            kind: AppointmentKind::Deadline,
            title: "Anmeldung".to_owned(),
            description: String::new(),
            location: String::new(),
            starts_at: Timestamp::new(1_800_000_000, 0).unwrap(),
            ends_at: None,
            time_zone: DEFAULT_TIME_ZONE.to_owned(),
        },
    )
    .await
    .unwrap()
    .id
}

async fn person(pool: &PgPool) -> PersonId {
    PersonId::new(
        sqlx::query_scalar("INSERT INTO person (kind) VALUES ('person') RETURNING id")
            .fetch_one(pool)
            .await
            .unwrap(),
    )
}

async fn event(pool: &PgPool, actor: PersonId) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO outbox (event, payload, actor, correlation_id) \
         VALUES ('appointment.updated', '{}', $1, gen_random_uuid()) RETURNING id",
    )
    .bind(actor.uuid())
    .fetch_one(pool)
    .await
    .unwrap()
}

fn user(appointment_id: AppointmentId, author_id: PersonId, body: &str) -> NewMessage {
    NewMessage::User {
        appointment_id,
        author_id,
        body: body.to_owned(),
    }
}

#[sqlx::test]
async fn user_message_round_trips(pool: PgPool) {
    let appointment = appointment(&pool).await;
    let author = person(&pool).await;
    let mut connection = pool.acquire().await.unwrap();

    let inserted = insert_message(&mut connection, &user(appointment, author, "Bin da 😀"))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(inserted.appointment_id, appointment);
    assert_eq!(inserted.author_id, author);
    assert_eq!(inserted.kind, MessageKind::User);
    assert_eq!(inserted.body.as_deref(), Some("Bin da 😀"));
    assert_eq!((inserted.params.clone(), inserted.event_id), (None, None));
    assert_eq!(inserted.deleted_at, None);

    let found = find_message(&mut connection, inserted.id).await.unwrap();
    assert_eq!(found, Some(inserted));
}

#[sqlx::test]
async fn system_message_round_trips_and_is_inserted_once_per_event(pool: PgPool) {
    let appointment = appointment(&pool).await;
    let rule = person(&pool).await;
    let event_id = event(&pool, rule).await;
    let new = NewMessage::System {
        appointment_id: appointment,
        author_id: rule,
        params: json!({"changed": ["title"], "n": 1}),
        event_id,
        created_at: Timestamp::new(1_800_000_000, 0).unwrap(),
    };
    let mut connection = pool.acquire().await.unwrap();

    let inserted = insert_message(&mut connection, &new)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(inserted.kind, MessageKind::System);
    assert_eq!(inserted.body, None);
    assert_eq!(inserted.params, Some(json!({"changed": ["title"], "n": 1})));
    assert_eq!(inserted.event_id, Some(event_id));
    assert_eq!(
        inserted.created_at,
        Timestamp::new(1_800_000_000, 0).unwrap()
    );

    assert_eq!(insert_message(&mut connection, &new).await.unwrap(), None);
    let all = list_messages_of_appointment(&mut connection, appointment, None, 10)
        .await
        .unwrap();
    assert_eq!(all, vec![inserted]);
}

#[sqlx::test]
async fn unknown_message_is_none(pool: PgPool) {
    let mut connection = pool.acquire().await.unwrap();
    let found = find_message(&mut connection, MessageId::new(Uuid::new_v4()))
        .await
        .unwrap();
    assert_eq!(found, None);
}

#[sqlx::test]
async fn find_returns_a_deleted_message_as_placeholder(pool: PgPool) {
    let appointment = appointment(&pool).await;
    let author = person(&pool).await;
    let mut connection = pool.acquire().await.unwrap();
    let inserted = insert_message(&mut connection, &user(appointment, author, "weg"))
        .await
        .unwrap()
        .unwrap();
    sqlx::query("UPDATE message SET body = NULL, deleted_at = now() WHERE id = $1")
        .bind(inserted.id.uuid())
        .execute(&mut *connection)
        .await
        .unwrap();

    let found = find_message(&mut connection, inserted.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(found.body, None);
    assert!(found.deleted_at.is_some());
}

#[sqlx::test]
async fn insert_does_not_check_the_body(pool: PgPool) {
    let appointment = appointment(&pool).await;
    let author = person(&pool).await;
    let mut connection = pool.acquire().await.unwrap();
    let error = insert_message(&mut connection, &user(appointment, author, ""))
        .await
        .unwrap_err();
    assert_eq!(
        error.as_database_error().and_then(|e| e.code()).as_deref(),
        Some("23514")
    );
}

/// Fügt `count` Nachrichten mit denselben und verschiedenen Anlagezeiten ein: Bei jeweils zwei
/// teilen sich die Zeilen `created_at` (eine Transaktion), die Kennung entscheidet.
async fn seed(pool: &PgPool, appointment: AppointmentId, author: PersonId, count: usize) {
    for pair in 0..count.div_ceil(2) {
        let mut transaction = pool.begin().await.unwrap();
        for index in pair * 2..(pair * 2 + 2).min(count) {
            insert_message(
                &mut transaction,
                &user(appointment, author, &format!("Nachricht {index}")),
            )
            .await
            .unwrap();
        }
        transaction.commit().await.unwrap();
    }
}

fn keys(messages: &[Message]) -> Vec<(Timestamp, Uuid)> {
    messages
        .iter()
        .map(|m| (m.created_at, m.id.uuid()))
        .collect()
}

#[sqlx::test]
async fn pages_run_backwards_and_are_returned_ascending(pool: PgPool) {
    let appointment = appointment(&pool).await;
    let other = self::appointment(&pool).await;
    let author = person(&pool).await;
    seed(&pool, appointment, author, 7).await;
    seed(&pool, other, author, 3).await;
    let mut connection = pool.acquire().await.unwrap();

    let all = list_messages_of_appointment(&mut connection, appointment, None, 100)
        .await
        .unwrap();
    assert_eq!(all.len(), 7);
    let mut sorted = keys(&all);
    sorted.sort();
    assert_eq!(keys(&all), sorted);
    assert!(all.iter().all(|m| m.appointment_id == appointment));

    let newest = list_messages_of_appointment(&mut connection, appointment, None, 3)
        .await
        .unwrap();
    assert_eq!(newest, all[4..]);

    let middle = list_messages_of_appointment(
        &mut connection,
        appointment,
        Some(MessageCursor::from(&newest[0])),
        3,
    )
    .await
    .unwrap();
    assert_eq!(middle, all[1..4]);

    let oldest = list_messages_of_appointment(
        &mut connection,
        appointment,
        Some(MessageCursor::from(&middle[0])),
        3,
    )
    .await
    .unwrap();
    assert_eq!(oldest, all[..1]);

    let beyond = list_messages_of_appointment(
        &mut connection,
        appointment,
        Some(MessageCursor::from(&oldest[0])),
        3,
    )
    .await
    .unwrap();
    assert_eq!(beyond, Vec::<Message>::new());
}

#[sqlx::test]
async fn messages_with_equal_creation_time_are_ordered_by_id(pool: PgPool) {
    let appointment = appointment(&pool).await;
    let author = person(&pool).await;
    let mut transaction = pool.begin().await.unwrap();
    for index in 0..5 {
        insert_message(
            &mut transaction,
            &user(appointment, author, &format!("gleichzeitig {index}")),
        )
        .await
        .unwrap();
    }
    transaction.commit().await.unwrap();
    let mut connection = pool.acquire().await.unwrap();

    let all = list_messages_of_appointment(&mut connection, appointment, None, 10)
        .await
        .unwrap();
    assert!(all.iter().all(|m| m.created_at == all[0].created_at));
    let ids: Vec<_> = all.iter().map(|m| m.id.uuid()).collect();
    let mut sorted = ids.clone();
    sorted.sort();
    assert_eq!(ids, sorted);

    let mut seen = Vec::new();
    let mut cursor = None;
    loop {
        let page = list_messages_of_appointment(&mut connection, appointment, cursor, 2)
            .await
            .unwrap();
        let Some(first) = page.first() else { break };
        cursor = Some(MessageCursor::from(first));
        seen.splice(0..0, page);
    }
    assert_eq!(seen, all);
}

#[sqlx::test]
async fn list_of_an_appointment_without_messages_is_empty(pool: PgPool) {
    let appointment = appointment(&pool).await;
    let mut connection = pool.acquire().await.unwrap();
    let all = list_messages_of_appointment(&mut connection, appointment, None, 10)
        .await
        .unwrap();
    assert!(all.is_empty());
}
