//! Planer für `message.posted` nach M-004 („Neue Terminnachricht“): Die Mitglieder des Teams
//! (einschließlich der Mitglieder seiner Unter-Teams) erfahren von jeder Nutzernachricht, nur
//! die Autorin oder der Autor nicht. Eine Benachrichtigung je Nachricht, keine Bündelung.
//!
//! Der Nachrichtentext steht weder in den Parametern noch im Text: Push-Meldungen erscheinen
//! auf dem Sperrbildschirm.

use chronos_core::{Error, OutboxEvent};
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use super::appointments::actor_display_name;
use super::{Planned, Planner};
use crate::register_planner;
use crate::teams::{TeamId, members_of_inherited};

/// Merker für einen Autor ohne Anzeigenamen; der Text („jemand“ / „someone“) steht im Katalog.
const UNKNOWN_AUTHOR: &str = "";

pub struct MessagePostedPlanner;

impl Planner for MessagePostedPlanner {
    const EVENT: &'static str = "message.posted";

    async fn plan(db: &mut PgConnection, event: &OutboxEvent) -> Result<Vec<Planned>, Error> {
        let Some(message_id) = event.payload["id"]
            .as_str()
            .and_then(|id| id.parse::<Uuid>().ok())
        else {
            tracing::warn!(
                event_id = event.id,
                "event without message id, nothing planned"
            );
            return Ok(Vec::new());
        };
        let Some(target) = load_target(db, message_id).await? else {
            tracing::info!(
                event_id = event.id,
                "message or appointment is gone, nothing planned"
            );
            return Ok(Vec::new());
        };

        let recipients: Vec<_> = members_of_inherited(db, target.team_id)
            .await?
            .into_iter()
            .filter(|person| person.uuid() != event.actor)
            .collect();
        let author = actor_display_name(db, event.actor).await?;
        let params = json!({
            "appointment_id": target.appointment_id,
            "title": target.title,
            "author": author.as_deref().unwrap_or(UNKNOWN_AUTHOR),
            "author_known": author.is_some(),
            "team": target.team_name,
            "url": format!("/termine/{}", target.appointment_id),
        });
        Ok(recipients
            .into_iter()
            .map(|recipient| Planned {
                recipient,
                params: params.clone(),
            })
            .collect())
    }
}
register_planner!(MessagePostedPlanner);

struct Target {
    appointment_id: Uuid,
    team_id: TeamId,
    team_name: String,
    title: String,
}

/// Systemnachrichten fallen heraus: Die Termin-Ereignisse melden sich schon selbst.
async fn load_target(
    db: &mut PgConnection,
    message_id: Uuid,
) -> Result<Option<Target>, sqlx::Error> {
    let row = sqlx::query!(
        r#"SELECT appointment.id AS appointment_id, appointment.title,
                  team.id AS team_id, team.name AS team_name
           FROM message
           JOIN appointment ON appointment.id = message.appointment_id
           JOIN team ON team.id = appointment.team_id
           WHERE message.id = $1
             AND message.deleted_at IS NULL
             AND message.kind = 'user'
             AND appointment.deleted_at IS NULL
             AND team.deleted_at IS NULL"#,
        message_id
    )
    .fetch_optional(db)
    .await?;
    Ok(row.map(|row| Target {
        appointment_id: row.appointment_id,
        team_id: TeamId::new(row.team_id),
        team_name: row.team_name,
        title: row.title,
    }))
}
