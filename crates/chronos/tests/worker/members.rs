//! Mitglieder-Ereignisse bis zur Zustellung (#462): Text in der Sprache des Empfängers und der
//! ganze Weg von `team.add_member`, `team.remove_member` und `team.leave` bis `sent` im Worker.

use std::sync::{Arc, Mutex};

use chronos_channels::{Channel, ChannelError, Charge, Message, Outcome, Target};
use chronos_core::{ActorKind, ConsumerRegistry, Environment, Frame, Outbox, Principal, Run};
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
    sqlx::query("UPDATE person SET display_name = 'Ada' WHERE id = $1")
        .bind(actor.id().uuid())
        .execute(&pool)
        .await
        .unwrap();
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
    /// Mitglied mit Push-Abo, Anzeigename und Sprache.
    async fn member(&self, name: &str, language: &str) -> Principal {
        let principal = self.frame.test_actor(ActorKind::Person).await.unwrap();
        let id = principal.id();
        sqlx::query("UPDATE person SET display_name = $2, language = $3 WHERE id = $1")
            .bind(id.uuid())
            .bind(name)
            .bind(language)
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
        principal
    }

    async fn run(&self, caller: &Principal, name: &str, params: Value) -> Value {
        self.frame
            .execute(caller, name, params, Uuid::new_v4(), Run::Apply)
            .await
            .unwrap()
            .result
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

fn subjects_and_texts(push: &Recorder) -> Vec<(String, String)> {
    let mut messages: Vec<(String, String)> = push
        .sent
        .lock()
        .unwrap()
        .iter()
        .map(|m| (m.subject.clone(), m.text.clone()))
        .collect();
    messages.sort();
    messages
}

#[sqlx::test]
async fn leaving_tells_the_remaining_members_in_their_language(pool: PgPool) {
    let setup = setup(pool).await;
    let leaver = setup.member("Eli", "de").await;
    setup.member("Ben", "en").await;
    setup.member("Cem", "de").await;
    let push = Recorder::default();
    setup
        .run(&leaver, "team.leave", json!({ "team_id": setup.team }))
        .await;

    setup.work(&push).await;

    assert_eq!(
        subjects_and_texts(&push),
        [
            (
                "A member left team Chor".to_owned(),
                "Eli left team Chor.".to_owned()
            ),
            (
                "Mitglied hat das Team Chor verlassen".to_owned(),
                "Eli hat das Team Chor verlassen.".to_owned()
            ),
        ]
    );
}

#[sqlx::test]
async fn a_removal_tells_the_removed_person_and_the_others_with_the_name_of_the_remover(
    pool: PgPool,
) {
    let setup = setup(pool).await;
    let removed = setup.member("Eli", "de").await;
    setup.member("Ben", "en").await;
    let push = Recorder::default();
    setup
        .run(
            &setup.actor,
            "team.remove_member",
            json!({ "team_id": setup.team, "person_id": removed.id().uuid() }),
        )
        .await;

    setup.work(&push).await;

    assert_eq!(
        subjects_and_texts(&push),
        [
            (
                "Member removed from team Chor".to_owned(),
                "Ada removed Eli from team Chor.".to_owned()
            ),
            (
                "Mitglied aus dem Team Chor entfernt".to_owned(),
                "Ada hat Eli aus dem Team Chor entfernt.".to_owned()
            ),
        ]
    );
}

#[sqlx::test]
async fn adding_a_person_ends_in_one_sent_row_for_them_and_a_rerun_sends_nothing_more(
    pool: PgPool,
) {
    let setup = setup(pool).await;
    let child: Uuid = sqlx::query_scalar(
        "INSERT INTO team (name, parent_team_id) VALUES ('Alt', $1) RETURNING id",
    )
    .bind(setup.team)
    .fetch_one(&setup.pool)
    .await
    .unwrap();
    sqlx::query("INSERT INTO membership (person_id, team_id) VALUES ($1, $2)")
        .bind(setup.actor.id().uuid())
        .bind(child)
        .execute(&setup.pool)
        .await
        .unwrap();
    let dora = setup.member("Dora", "de").await;
    let push = Recorder::default();
    setup
        .run(
            &setup.actor,
            "team.add_member",
            json!({ "team_id": child, "person_id": dora.id().uuid() }),
        )
        .await;

    setup.work(&push).await;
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
            dora.id().uuid(),
            "push".to_owned(),
            "sent".to_owned(),
            setup.actor.id().uuid()
        )]
    );
    assert_eq!(
        subjects_and_texts(&push),
        [(
            "Du bist jetzt im Team Alt".to_owned(),
            "Ada hat dich zum Team Alt hinzugefügt.".to_owned()
        )]
    );
}
