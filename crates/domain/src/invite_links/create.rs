//! Operation `invite_link.create`: erzeugt einen Einladungslink für ein Team oder einen Termin.
//! Das Token steht nur in dieser Antwort; gespeichert wird allein der Hash (ADR-008, QA-007).

use chronos_core::invite_token::InviteToken;
use chronos_core::schema::JsonSchema;
use chronos_core::time;
use chronos_core::{
    Change, Context, Error, ErrorCode, Event, Mode, Operation, Scope, register_operation,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::{
    InviteLinkId, InviteLinkTarget, LINK_LIFETIME_DAYS, require_member, target_of, team_of,
};
use crate::appointments::AppointmentId;
use crate::teams::TeamId;

const TEAM_PATH: &str = "/beitreten";
const APPOINTMENT_PATH: &str = "/gast";

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct CreateInviteLink {
    /// Team to invite to. Exactly one of `team_id` and `appointment_id` is required.
    pub team_id: Option<TeamId>,
    /// Appointment to invite a guest to. Exactly one of `team_id` and `appointment_id` is
    /// required.
    pub appointment_id: Option<AppointmentId>,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct InviteLinkCreated {
    pub id: InviteLinkId,
    /// `team` or `appointment`.
    pub kind: String,
    /// The secret. Only this response contains it; it cannot be read again.
    pub token: String,
    /// `/gast` for appointment links, `/beitreten` for team links. The client builds the link
    /// as origin + path + `#` + token.
    pub path: String,
    /// When the link stops working (RFC 3339, UTC).
    pub expires_at: String,
    /// `true` if the team is a sub-team: joining with an account is refused, only guests may
    /// join. Always `false` for appointment links.
    pub guests_only: bool,
}

pub struct InviteLinkCreate;

impl Operation for InviteLinkCreate {
    type Params = CreateInviteLink;
    type Output = InviteLinkCreated;
    const NAME: &'static str = "invite_link.create";
    const DESCRIPTION: &'static str = "Creates an invite link for a team (`team_id`) or an appointment (`appointment_id`), exactly one of them. Any member of the team (directly or through a sub-team) may create links; several links per target are allowed. Non-members, guests, unknown and deleted targets all get the same `not_found`. Appointment links work for meetings that are not cancelled (otherwise `validation_error` on `appointment` with reason `no_response` or `cancelled`) until 30 days after the appointment ends; team links work for 30 days. The token is returned only here.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &CreateInviteLink) -> Scope {
        Scope::Authenticated
    }

    async fn run(
        ctx: &mut Context<'_>,
        params: CreateInviteLink,
    ) -> Result<InviteLinkCreated, Error> {
        let target = target_of(params.team_id, params.appointment_id)?;
        let team = team_of(ctx.db(), target).await?;
        let team = require_member(ctx, team).await?;

        let (kind, path, guests_only) = match target {
            InviteLinkTarget::Team(_) => {
                let sub_team = sqlx::query_scalar!(
                    r#"SELECT parent_team_id IS NOT NULL AS "sub_team!" FROM team WHERE id = $1"#,
                    team.uuid()
                )
                .fetch_one(ctx.db())
                .await?;
                ("team", TEAM_PATH, sub_team)
            }
            InviteLinkTarget::Appointment(_) => ("appointment", APPOINTMENT_PATH, false),
        };

        let token = InviteToken::generate().map_err(|_| Error::new(ErrorCode::Internal))?;
        let hash = token.hash();
        let caller = ctx.principal().id();
        let lifetime_hours = LINK_LIFETIME_DAYS * 24;

        let created = match target {
            InviteLinkTarget::Team(team) => sqlx::query!(
                r#"INSERT INTO invite_link (kind, team_id, token_hash, created_by, expires_at)
                       VALUES ('team', $1, $2, $3, now() + $4::bigint * interval '1 hour')
                       RETURNING id,
                         (extract(epoch FROM expires_at) * 1000000)::bigint AS "expires_micros!""#,
                team.uuid(),
                hash.as_slice(),
                caller.uuid(),
                lifetime_hours,
            )
            .fetch_one(ctx.db())
            .await
            .map(|row| (row.id, row.expires_micros))?,
            InviteLinkTarget::Appointment(appointment) => {
                let appointment_row = sqlx::query!(
                    r#"SELECT kind, status,
                              (extract(epoch FROM ends_at + $2::bigint * interval '1 hour')
                               * 1000000)::bigint AS expires_micros
                       FROM appointment WHERE id = $1 AND deleted_at IS NULL FOR SHARE"#,
                    appointment.uuid(),
                    lifetime_hours,
                )
                .fetch_optional(ctx.db())
                .await?
                .ok_or_else(Error::not_found)?;
                if appointment_row.kind != "meeting" {
                    return Err(invalid("no_response"));
                }
                if appointment_row.status == "cancelled" {
                    return Err(invalid("cancelled"));
                }
                let expires_micros = appointment_row
                    .expires_micros
                    .ok_or_else(|| invalid("no_response"))?;
                let id = sqlx::query_scalar!(
                    "INSERT INTO invite_link (kind, appointment_id, token_hash, created_by) \
                     VALUES ('appointment', $1, $2, $3) RETURNING id",
                    appointment.uuid(),
                    hash.as_slice(),
                    caller.uuid(),
                )
                .fetch_one(ctx.db())
                .await?;
                (id, expires_micros)
            }
        };
        let (id, expires_micros) = created;
        let expires_at = time::from_micros(expires_micros)
            .map_err(|_| Error::new(ErrorCode::Internal))?
            .to_string();
        let link_id = InviteLinkId::new(id);

        ctx.record_change(Change {
            bundle_id: None,
            action: "invite_link.create".to_owned(),
            object_kind: "invite_link".to_owned(),
            object_id: id,
            previous_state: None,
            new_state: Some(json!({ "kind": kind, "target": target_json(target) })),
        })?;
        ctx.emit(Event {
            name: "invite_link.created".to_owned(),
            payload: json!({ "id": link_id, "kind": kind, "target": target_json(target) }),
        })?;
        Ok(InviteLinkCreated {
            id: link_id,
            kind: kind.to_owned(),
            token: token.as_str().to_owned(),
            path: path.to_owned(),
            expires_at,
            guests_only,
        })
    }
}
register_operation!(InviteLinkCreate);

/// Ziel im Verlauf und im Ereignis, ohne Token.
pub(super) fn target_json(target: InviteLinkTarget) -> serde_json::Value {
    match target {
        InviteLinkTarget::Team(team) => json!({ "team_id": team }),
        InviteLinkTarget::Appointment(appointment) => json!({ "appointment_id": appointment }),
    }
}

fn invalid(reason: &str) -> Error {
    Error::new(ErrorCode::ValidationError)
        .with("field", "appointment")
        .with("reason", reason)
}
