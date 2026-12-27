//! Operation `guest.claim`: Eine angemeldete Person übernimmt das Handeln ihrer Gast-Identität
//! (Antworten) auf ihr Konto und bekommt dabei den Zugang des Links. Ohne Gast-Identität genügt
//! das Token des Links; dann gibt es nichts zu übernehmen und nur der Zugang entsteht.

use chronos_core::guest::GuestToken;
use chronos_core::invite_links::{InviteLink, InviteLinkTarget, find_valid, find_valid_by_id};
use chronos_core::invite_token::InviteToken;
use chronos_core::schema::JsonSchema;
use chronos_core::{
    Change, Context, Error, ErrorCode, Event, Mode, Operation, PersonId, Scope, register_operation,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use super::redeem::join_root_team;
use crate::appointments::{AppointmentId, grant_appointment_access};
use crate::teams::TeamId;

const RETURN_TOKEN: &str = "return_token";
const LINK_TOKEN: &str = "link_token";

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct ClaimGuest {
    /// The secret return token of the guest identity. Exactly one of `return_token` and
    /// `link_token` is required.
    #[serde(default)]
    pub return_token: Option<String>,
    /// The token from the fragment of an appointment guest link or a team link, for a person
    /// who has no guest identity yet (nothing to take over, only the access is added).
    #[serde(default)]
    pub link_token: Option<String>,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct GuestClaimed {
    /// The team the person joined or is a member of (team link), otherwise `null`.
    pub team_id: Option<TeamId>,
    /// The appointment the person now has access to (appointment guest link), otherwise `null`.
    pub appointment_id: Option<AppointmentId>,
    /// Responses of the guest identity that now belong to the account.
    pub responses_taken_over: i64,
    /// Responses of the guest identity dropped because the account had already answered that
    /// appointment.
    pub responses_dropped: i64,
}

pub struct GuestClaim;

impl Operation for GuestClaim {
    type Params = ClaimGuest;
    type Output = GuestClaimed;
    const NAME: &'static str = "guest.claim";
    const DESCRIPTION: &'static str = "Takes over what a guest identity did into the signed-in account: its responses move to the account (if the account has already answered an appointment, the account's answer stays), its cookie and return token are removed and the guest person is anonymised. The account gets the access of the guest link: for an appointment guest link access to that appointment only (read, set the own response, until the appointment ended plus 30 days), for the link of a root team membership of that team (as `team_link.redeem`). Instead of `return_token`, `link_token` may carry the token of the link for a person who never answered as a guest. Unknown, used, revoked and expired tokens, deleted targets and guest callers all get the same `not_found`; the link of a sub-team is refused with `validation_error` on the token field with reason `guests_only`; none or both tokens give `validation_error` on `token` with reason `exactly_one`.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &ClaimGuest) -> Scope {
        Scope::Authenticated
    }

    async fn run(ctx: &mut Context<'_>, params: ClaimGuest) -> Result<GuestClaimed, Error> {
        let account = ctx.principal().id();
        let (field, guest, link) = match (params.return_token, params.link_token) {
            (Some(token), None) => {
                let (guest, link) = find_guest(ctx.db(), &GuestToken::from_value(token))
                    .await?
                    .ok_or_else(Error::not_found)?;
                (RETURN_TOKEN, Some(guest), link)
            }
            (None, Some(token)) => {
                let link = find_valid(ctx.db(), &InviteToken::from_fragment(&token))
                    .await?
                    .ok_or_else(Error::not_found)?;
                (LINK_TOKEN, None, link)
            }
            _ => {
                return Err(Error::new(ErrorCode::ValidationError)
                    .with("field", "token")
                    .with("reason", "exactly_one"));
            }
        };

        let (team_id, appointment_id) = match link.target {
            InviteLinkTarget::Team(team) => {
                let team = TeamId::new(team);
                join_root_team(ctx, link.id, team, account, field).await?;
                (Some(team), None)
            }
            InviteLinkTarget::Appointment(appointment) => {
                let appointment = AppointmentId::new(appointment);
                grant_access(ctx, &link, appointment, account).await?;
                (None, Some(appointment))
            }
        };

        let (responses_taken_over, responses_dropped) = match guest {
            Some(guest) => take_over(ctx.db(), guest, account).await?,
            None => (0, 0),
        };

        ctx.record_change(Change {
            bundle_id: None,
            action: "guest.claim".to_owned(),
            object_kind: "invite_link".to_owned(),
            object_id: link.id.uuid(),
            previous_state: None,
            new_state: Some(json!({
                "person_id": account,
                "guest_person_id": guest,
                "responses_taken_over": responses_taken_over,
                "responses_dropped": responses_dropped,
            })),
        })?;
        ctx.emit(Event {
            name: "guest.claimed".to_owned(),
            payload: json!({
                "person_id": account,
                "link_id": link.id,
                "team_id": team_id,
                "appointment_id": appointment_id,
            }),
        })?;
        Ok(GuestClaimed {
            team_id,
            appointment_id,
            responses_taken_over,
            responses_dropped,
        })
    }
}
register_operation!(GuestClaim);

/// Die Gast-Person zum Rückkehr-Token und ihr gültiger Link. Die Zeile wird gesperrt: Zwei
/// gleichzeitige Übernahmen mit demselben Token finden nur eine Zeile.
async fn find_guest(
    connection: &mut PgConnection,
    return_token: &GuestToken,
) -> Result<Option<(PersonId, InviteLink)>, sqlx::Error> {
    let hash = return_token.hash();
    let Some(row) = sqlx::query!(
        "SELECT person_id, link_id FROM guest WHERE return_hash = $1 FOR UPDATE",
        hash.as_slice()
    )
    .fetch_optional(&mut *connection)
    .await?
    else {
        return Ok(None);
    };
    let link = find_valid_by_id(
        &mut *connection,
        chronos_core::invite_links::InviteLinkId::new(row.link_id),
    )
    .await?;
    Ok(link.map(|link| (PersonId::new(row.person_id), link)))
}

/// Gibt dem Konto Zugang zum Termin. Das Team wird geteilt gesperrt, damit ein gleichzeitiges
/// `team.delete` wartet; danach gilt der Link erneut.
async fn grant_access(
    ctx: &mut Context<'_>,
    link: &InviteLink,
    appointment: AppointmentId,
    account: PersonId,
) -> Result<(), Error> {
    let team = sqlx::query_scalar!(
        "SELECT team_id FROM appointment WHERE id = $1 AND deleted_at IS NULL",
        appointment.uuid()
    )
    .fetch_optional(ctx.db())
    .await?
    .ok_or_else(Error::not_found)?;
    sqlx::query_scalar!(
        "SELECT id FROM team WHERE id = $1 AND deleted_at IS NULL FOR SHARE",
        team
    )
    .fetch_optional(ctx.db())
    .await?
    .ok_or_else(Error::not_found)?;
    if find_valid_by_id(ctx.db(), link.id).await?.is_none() {
        return Err(Error::not_found());
    }
    grant_appointment_access(ctx.db(), account, appointment).await?;
    Ok(())
}

/// Überträgt die Antworten der Gast-Person auf das Konto und löst die Gast-Identität auf.
/// Gibt `(übernommen, verworfen)` zurück.
async fn take_over(
    connection: &mut PgConnection,
    guest: PersonId,
    account: PersonId,
) -> Result<(i64, i64), sqlx::Error> {
    // `DO NOTHING` statt vorherigem Löschen: Eine gleichzeitige Antwort des Kontos zum selben
    // Termin gewinnt, ohne dass die Übernahme an der Eindeutigkeit scheitert.
    let taken = sqlx::query!(
        "INSERT INTO response (appointment_id, person_id, status, created_at, updated_at) \
         SELECT appointment_id, $2, status, created_at, updated_at FROM response \
         WHERE person_id = $1 \
         ON CONFLICT (appointment_id, person_id) DO NOTHING",
        guest.uuid(),
        account.uuid()
    )
    .execute(&mut *connection)
    .await?
    .rows_affected();
    let all = sqlx::query!("DELETE FROM response WHERE person_id = $1", guest.uuid())
        .execute(&mut *connection)
        .await?
        .rows_affected();
    anonymise(connection, guest.uuid()).await?;
    let taken = i64::try_from(taken).unwrap_or(i64::MAX);
    let all = i64::try_from(all).unwrap_or(i64::MAX);
    Ok((taken, all - taken))
}

/// Entfernt Cookie und Rückkehr-Token (die `guest`-Zeile), die Mitgliedschaften und alles
/// Persönliche der Gast-Person. Die Person selbst bleibt als Akteur im Verlauf.
async fn anonymise(connection: &mut PgConnection, person: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query!("DELETE FROM guest WHERE person_id = $1", person)
        .execute(&mut *connection)
        .await?;
    sqlx::query!("DELETE FROM membership WHERE person_id = $1", person)
        .execute(&mut *connection)
        .await?;
    sqlx::query!("DELETE FROM push_subscription WHERE person = $1", person)
        .execute(&mut *connection)
        .await?;
    sqlx::query!("DELETE FROM email_confirmation WHERE person = $1", person)
        .execute(&mut *connection)
        .await?;
    sqlx::query!(
        "UPDATE person SET display_name = NULL, notify_email = NULL, \
         notify_email_confirmed_at = NULL WHERE id = $1",
        person
    )
    .execute(connection)
    .await?;
    Ok(())
}
