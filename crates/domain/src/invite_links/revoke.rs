//! Operation `invite_link.revoke`: widerruft einen Einladungslink. Danach liefert
//! [`super::find_valid`] nichts mehr.

use chronos_core::schema::JsonSchema;
use chronos_core::{Change, Context, Error, Event, Mode, Operation, Scope, register_operation};
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::create::target_json;
use super::{InviteLinkId, InviteLinkTarget, require_member};
use crate::appointments::AppointmentId;
use crate::teams::TeamId;

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct RevokeInviteLink {
    /// Identifier of the invite link to revoke.
    pub link_id: InviteLinkId,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct InviteLinkRevoked {
    pub id: InviteLinkId,
}

pub struct InviteLinkRevoke;

impl Operation for InviteLinkRevoke {
    type Params = RevokeInviteLink;
    type Output = InviteLinkRevoked;
    const NAME: &'static str = "invite_link.revoke";
    const DESCRIPTION: &'static str = "Revokes an invite link. Any member of the target's team (directly or through a sub-team) may revoke; revoking again changes nothing. Non-members, guests and unknown identifiers all get the same `not_found`.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &RevokeInviteLink) -> Scope {
        Scope::Authenticated
    }

    async fn run(
        ctx: &mut Context<'_>,
        params: RevokeInviteLink,
    ) -> Result<InviteLinkRevoked, Error> {
        let id = params.link_id;
        let link = sqlx::query!(
            "SELECT team_id, appointment_id FROM invite_link WHERE id = $1",
            id.uuid()
        )
        .fetch_optional(ctx.db())
        .await?
        .ok_or_else(Error::not_found)?;
        let target = match (link.team_id, link.appointment_id) {
            (Some(team), None) => InviteLinkTarget::Team(TeamId::new(team)),
            (None, Some(appointment)) => {
                InviteLinkTarget::Appointment(AppointmentId::new(appointment))
            }
            _ => return Err(Error::not_found()),
        };
        // Auch für einen gelöschten Termin: Das Team lebt, also darf das Mitglied widerrufen.
        let team = match target {
            InviteLinkTarget::Team(team) => Some(team),
            InviteLinkTarget::Appointment(appointment) => sqlx::query_scalar!(
                "SELECT team_id FROM appointment WHERE id = $1",
                appointment.uuid()
            )
            .fetch_optional(ctx.db())
            .await?
            .map(TeamId::new),
        };
        require_member(ctx, team).await?;

        let revoked = sqlx::query_scalar!(
            "UPDATE invite_link SET revoked_at = now() WHERE id = $1 AND revoked_at IS NULL \
             RETURNING id",
            id.uuid()
        )
        .fetch_optional(ctx.db())
        .await?;
        if revoked.is_some() {
            ctx.record_change(Change {
                bundle_id: None,
                action: "invite_link.revoke".to_owned(),
                object_kind: "invite_link".to_owned(),
                object_id: id.uuid(),
                previous_state: Some(json!({ "revoked": false })),
                new_state: Some(json!({ "revoked": true })),
            })?;
            ctx.emit(Event {
                name: "invite_link.revoked".to_owned(),
                payload: json!({ "id": id, "target": target_json(target) }),
            })?;
        }
        Ok(InviteLinkRevoked { id })
    }
}
register_operation!(InviteLinkRevoke);
