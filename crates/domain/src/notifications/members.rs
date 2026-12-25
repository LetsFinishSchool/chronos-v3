//! Planer für die Mitglieder-Ereignisse nach M-004: `team.member_added`, `team.member_removed`
//! und `team.member_left`.
//!
//! Empfänger sind nur Personen mit Konto (Gäste und Regeln nie). Wer ein Mitglied entfernt oder
//! ein Team verlässt, bekommt keine Meldung darüber; die hinzugefügte Person immer, auch beim
//! Beitritt per Link.
//! Die Mitglieder eines Teams sind seit #481 nur die mit eigener Zeile im Team, ohne Vererbung
//! aus Unter-Teams. Wie bei den Termin-Ereignissen werden die Empfänger erst beim Planen aus
//! der Datenbank abgeleitet.

use chronos_core::{Error, OutboxEvent, PersonId};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use super::{Planned, Planner};
use crate::register_planner;
use crate::teams::{TeamId, person_members_of};

pub struct MemberAddedPlanner;

impl Planner for MemberAddedPlanner {
    const EVENT: &'static str = "team.member_added";

    async fn plan(db: &mut PgConnection, event: &OutboxEvent) -> Result<Vec<Planned>, Error> {
        let Some((team, person)) = team_and_person(event) else {
            return Ok(Vec::new());
        };
        let Some(team_name) = live_team_name(db, team).await? else {
            return Ok(Vec::new());
        };
        let recipients = if is_account(db, person).await? {
            vec![person]
        } else {
            Vec::new()
        };
        let params = params(db, event, team, &team_name, person).await?;
        Ok(planned(recipients, &params))
    }
}
register_planner!(MemberAddedPlanner);

pub struct MemberRemovedPlanner;

impl Planner for MemberRemovedPlanner {
    const EVENT: &'static str = "team.member_removed";

    async fn plan(db: &mut PgConnection, event: &OutboxEvent) -> Result<Vec<Planned>, Error> {
        let Some((team, person)) = team_and_person(event) else {
            return Ok(Vec::new());
        };
        let Some(team_name) = live_team_name(db, team).await? else {
            return Ok(Vec::new());
        };
        // Die entfernte Person gehört nicht mehr zu den Mitgliedern und steht deshalb gesondert
        // dabei; ein Gast bekommt auch hier nichts.
        let mut recipients = person_members_of(db, team).await?;
        if is_account(db, person).await? && !recipients.contains(&person) {
            recipients.push(person);
        }
        recipients.retain(|recipient| recipient.uuid() != event.actor);
        let params = params(db, event, team, &team_name, person).await?;
        Ok(planned(recipients, &params))
    }
}
register_planner!(MemberRemovedPlanner);

pub struct MemberLeftPlanner;

impl Planner for MemberLeftPlanner {
    const EVENT: &'static str = "team.member_left";

    async fn plan(db: &mut PgConnection, event: &OutboxEvent) -> Result<Vec<Planned>, Error> {
        let Some((team, person)) = team_and_person(event) else {
            return Ok(Vec::new());
        };
        let Some(team_name) = live_team_name(db, team).await? else {
            return Ok(Vec::new());
        };
        let recipients = person_members_of(db, team)
            .await?
            .into_iter()
            .filter(|recipient| *recipient != person && recipient.uuid() != event.actor)
            .collect();
        let params = params(db, event, team, &team_name, person).await?;
        Ok(planned(recipients, &params))
    }
}
register_planner!(MemberLeftPlanner);

fn planned(recipients: Vec<PersonId>, params: &Value) -> Vec<Planned> {
    recipients
        .into_iter()
        .map(|recipient| Planned {
            recipient,
            params: params.clone(),
        })
        .collect()
}

fn team_and_person(event: &OutboxEvent) -> Option<(TeamId, PersonId)> {
    let id = |field: &str| {
        event.payload[field]
            .as_str()
            .and_then(|id| id.parse::<Uuid>().ok())
    };
    let ids = id("team_id").zip(id("person_id"));
    if ids.is_none() {
        tracing::warn!(event_id = event.id, event = %event.name, "event without team or person id, nothing planned");
    }
    ids.map(|(team, person)| (TeamId::new(team), PersonId::new(person)))
}

/// Name des Teams, wenn es nicht gelöscht ist; sonst gibt es nichts mehr, wohin die Meldung
/// führen könnte.
async fn live_team_name(
    db: &mut PgConnection,
    team: TeamId,
) -> Result<Option<String>, sqlx::Error> {
    let name = sqlx::query_scalar!(
        "SELECT name FROM team WHERE id = $1 AND deleted_at IS NULL",
        team.uuid()
    )
    .fetch_optional(&mut *db)
    .await?;
    if name.is_none() {
        tracing::info!(team = %team.uuid(), "team is gone, nothing planned");
    }
    Ok(name)
}

async fn is_account(db: &mut PgConnection, person: PersonId) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT 1 FROM person WHERE id = $1 AND kind = 'person') AS "account!""#,
        person.uuid()
    )
    .fetch_one(db)
    .await
}

async fn display_name(db: &mut PgConnection, person: Uuid) -> Result<Option<String>, sqlx::Error> {
    let name = sqlx::query_scalar!("SELECT display_name FROM person WHERE id = $1", person)
        .fetch_optional(db)
        .await?
        .flatten();
    Ok(name.filter(|name| !name.trim().is_empty()))
}

/// Namen leer, wenn es keinen Anzeigenamen gibt; die Texte sagen dann „jemand“ / „someone“
/// (`actor_known`, `person_known`).
async fn params(
    db: &mut PgConnection,
    event: &OutboxEvent,
    team: TeamId,
    team_name: &str,
    person: PersonId,
) -> Result<Value, sqlx::Error> {
    let actor = display_name(db, event.actor).await?;
    let member = display_name(db, person.uuid()).await?;
    Ok(json!({
        "team_id": team,
        "team": team_name,
        "person": member.as_deref().unwrap_or(""),
        "person_known": member.is_some(),
        "actor": actor.as_deref().unwrap_or(""),
        "actor_known": actor.is_some(),
        "url": format!("/teams/{}", team.uuid()),
    }))
}
