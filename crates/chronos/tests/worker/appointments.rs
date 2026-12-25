//! Termin-Ereignisse bis zur Zustellung (#251): Text in der Sprache des Empfängers mit der Zeit
//! in der Zone des Termins, und der ganze Weg von `appointment.create` bis `sent` im Worker.

use std::sync::{Arc, Mutex};

use chronos_channels::{Channel, ChannelError, Charge, Message, Outcome, Target};
use chronos_core::{
    ActorKind, ConsumerRegistry, Environment, Frame, Outbox, PersonId, Principal, Run,
};
use chronos_domain::notifications::planned_events;
use chronos_i18n::Catalog;
use chronos_worker::{ChannelRegistry, DeliveryConfig, PlanConsumer, Renderer, deliver_due};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

/// Testkanal `push`: hält jede gesendete Nachricht mit dem Empfänger fest.
#[derive(Clone, Default)]
struct Recorder {
    sent: Arc<Mutex<Vec<Message>>>,
}

impl Channel for Recorder {
    fn name(&self) -> &'static str {
        "push"
    }

    async fn send(
        &self,
        message: &Message,
        _: &Target,
        _: &Charge,
    ) -> Result<Outcome, ChannelError> {
        self.sent.lock().unwrap().push(message.clone());
        Ok(Outcome::Delivered)
    }
}

struct Setup {
    frame: Frame,
    pool: PgPool,
    actor: Principal,
    team: Uuid,
}

async fn setup(pool: PgPool) -> Setup {
    let frame = Frame::new(pool.clone(), Environment::Test);
    let actor = frame.test_actor(ActorKind::Person).await.unwrap();
    let team: Uuid = sqlx::query_scalar("INSERT INTO team (name) VALUES ('Chor') RETURNING id")
        .fetch_one(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO membership (person_id, team_id) VALUES ($1, $2)")
        .bind(actor.id().uuid())
        .bind(team)
        .execute(&pool)
        .await
        .unwrap();
    Setup {
        frame,
        pool,
        actor,
        team,
    }
}

impl Setup {
    /// Mitglied mit Push-Abo; `language` und `time_zone` wie in `person`.
    async fn member(&self, language: &str, time_zone: Option<&str>) -> PersonId {
        let principal = self.frame.test_actor(ActorKind::Person).await.unwrap();
        let id = principal.id();
        sqlx::query("UPDATE person SET language = $2, time_zone = $3 WHERE id = $1")
            .bind(id.uuid())
            .bind(language)
            .bind(time_zone)
            .execute(&self.pool)
            .await
            .unwrap();
        sqlx::query("INSERT INTO membership (person_id, team_id) VALUES ($1, $2)")
            .bind(id.uuid())
            .bind(self.team)
            .execute(&self.pool)
            .await
            .unwrap();
        sqlx::query(
            "INSERT INTO push_subscription (person, endpoint, p256dh, auth) \
             VALUES ($1, $2, 'k', 'a')",
        )
        .bind(id.uuid())
        .bind(format!("https://push.example/{}", id.uuid()))
        .execute(&self.pool)
        .await
        .unwrap();
        id
    }

    async fn run(&self, name: &str, params: Value) -> Value {
        self.frame
            .execute(&self.actor, name, params, Uuid::new_v4(), Run::Apply)
            .await
            .unwrap()
            .result
    }

    async fn create_in_new_york(&self) -> String {
        let created = self
            .run(
                "appointment.create",
                json!({
                    "team_id": self.team,
                    "kind": "meeting",
                    "title": "Probe",
                    "time_zone": "America/New_York",
                    "starts_local": "2027-07-01T12:30",
                    "ends_local": "2027-07-01T14:00",
                }),
            )
            .await;
        created["id"].as_str().unwrap().to_owned()
    }

    /// Verarbeitet die Outbox mit den echten Planern und liefert danach alles Fällige aus.
    async fn work(&self, push: &Recorder) {
        let delivery_frame = Frame::new(self.pool.clone(), Environment::Production);
        let mut consumers = ConsumerRegistry::new();
        for event in planned_events() {
            consumers.register(event, PlanConsumer::new(delivery_frame.clone()));
        }
        Outbox::new(self.pool.clone())
            .process_batch(&consumers, 50)
            .await
            .unwrap();

        let mut channels = ChannelRegistry::new();
        channels.register(push.clone());
        let renderer = Renderer::new(Catalog::new());
        let config = DeliveryConfig::default();
        while deliver_due(&delivery_frame, &channels, &renderer, &config).await > 0 {}
    }
}

#[sqlx::test]
async fn the_text_is_in_the_language_of_the_recipient_and_the_zone_of_the_appointment(
    pool: PgPool,
) {
    let setup = setup(pool).await;
    setup.member("de", Some("Asia/Tokyo")).await;
    setup.member("en", Some("Europe/Berlin")).await;
    let id = setup.create_in_new_york().await;
    let push = Recorder::default();

    setup.work(&push).await;

    let mut messages = push.sent.lock().unwrap().clone();
    messages.sort_by(|a, b| a.subject.cmp(&b.subject));
    assert_eq!(messages.len(), 2);
    let (de, en) = (&messages[0], &messages[1]);
    assert_eq!(de.subject, "Neuer Termin: Probe");
    assert_eq!(
        de.text,
        "Jemand hat im Team Chor den Termin „Probe“ angelegt. Beginn: 01.07.2027, 12:30 EDT."
    );
    assert_eq!(en.subject, "New appointment: Probe");
    assert_eq!(
        en.text,
        "Someone created the appointment \"Probe\" in team Chor. Starts: 2027-07-01 12:30 EDT."
    );
    assert_eq!(de.url, format!("/termine/{id}"));
}

#[sqlx::test]
async fn a_move_names_the_new_and_the_previous_start_and_a_cancellation_the_planned_one(
    pool: PgPool,
) {
    let setup = setup(pool).await;
    setup.member("de", None).await;
    let id = setup.create_in_new_york().await;
    setup
        .run(
            "appointment.update",
            json!({ "id": id, "starts_local": "2027-07-01T13:30", "ends_local": "2027-07-01T15:00" }),
        )
        .await;
    setup.run("appointment.cancel", json!({ "id": id })).await;
    let push = Recorder::default();

    setup.work(&push).await;

    let texts: Vec<String> = push
        .sent
        .lock()
        .unwrap()
        .iter()
        .map(|m| m.text.clone())
        .collect();
    assert_eq!(texts.len(), 3);
    assert!(
        texts.iter().any(|text| text
            .contains("Neuer Beginn: 01.07.2027, 13:30 EDT (bisher 01.07.2027, 12:30 EDT).")),
        "{texts:?}"
    );
    assert!(
        texts
            .iter()
            .any(|text| text.contains("abgesagt. Er hätte am 01.07.2027, 13:30 EDT stattgefunden.")),
        "{texts:?}"
    );
}

#[sqlx::test]
async fn creating_an_appointment_ends_in_sent_rows_for_the_members_but_not_the_actor(pool: PgPool) {
    let setup = setup(pool).await;
    let member = setup.member("de", None).await;
    setup.create_in_new_york().await;
    let push = Recorder::default();

    setup.work(&push).await;

    let rows: Vec<(Uuid, String, String, Uuid)> = sqlx::query_as(
        "SELECT recipient, channel, status, trigger_actor FROM notification ORDER BY recipient",
    )
    .fetch_all(&setup.pool)
    .await
    .unwrap();
    assert_eq!(
        rows,
        [(
            member.uuid(),
            "push".to_owned(),
            "sent".to_owned(),
            setup.actor.id().uuid()
        )]
    );
    assert_eq!(push.sent.lock().unwrap().len(), 1);
}

impl Setup {
    async fn post_message(&self, appointment: &str, body: &str) {
        self.run(
            "message.post",
            json!({ "appointment_id": appointment, "body": body }),
        )
        .await;
    }
}

#[sqlx::test]
async fn a_message_ends_in_sent_rows_in_the_language_of_the_recipients_without_its_text(
    pool: PgPool,
) {
    let setup = setup(pool).await;
    let german = setup.member("de", None).await;
    let english = setup.member("en", None).await;
    sqlx::query("UPDATE person SET display_name = 'Ada' WHERE id = $1")
        .bind(setup.actor.id().uuid())
        .execute(&setup.pool)
        .await
        .unwrap();
    let id = setup.create_in_new_york().await;
    let push = Recorder::default();
    setup.work(&push).await;
    push.sent.lock().unwrap().clear();
    sqlx::query("DELETE FROM notification")
        .execute(&setup.pool)
        .await
        .unwrap();

    setup.post_message(&id, "Geheimer Nachrichtentext").await;
    setup.work(&push).await;

    let mut messages = push.sent.lock().unwrap().clone();
    messages.sort_by(|a, b| a.subject.cmp(&b.subject));
    assert_eq!(messages.len(), 2);
    let (de, en) = (&messages[0], &messages[1]);
    assert_eq!(de.subject, "Neue Nachricht zu „Probe“");
    assert_eq!(
        de.text,
        "Ada hat im Team Chor zum Termin „Probe“ geschrieben."
    );
    assert_eq!(en.subject, "New message on \"Probe\"");
    assert_eq!(
        en.text,
        "Ada wrote on the appointment \"Probe\" in team Chor."
    );
    assert_eq!(de.url, format!("/termine/{id}"));
    for message in &messages {
        assert!(!message.subject.contains("Geheimer"));
        assert!(!message.text.contains("Geheimer"));
    }
    let rows: Vec<(Uuid, String, String)> = sqlx::query_as(
        "SELECT recipient, channel, status FROM notification WHERE kind = 'message.posted' \
         ORDER BY recipient",
    )
    .fetch_all(&setup.pool)
    .await
    .unwrap();
    let mut expected = vec![
        (german.uuid(), "push".to_owned(), "sent".to_owned()),
        (english.uuid(), "push".to_owned(), "sent".to_owned()),
    ];
    expected.sort();
    assert_eq!(rows, expected);
}
