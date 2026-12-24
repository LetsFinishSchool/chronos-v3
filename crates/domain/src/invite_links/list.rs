//! Operation `invite_link.list`: die Links eines Teams oder Termins, nie mit Token.

use chronos_core::schema::JsonSchema;
use chronos_core::time;
use chronos_core::{Context, Error, ErrorCode, Mode, Operation, Scope, register_operation};
use serde::{Deserialize, Serialize};

use super::{
    InviteLinkId, InviteLinkTarget, LINK_LIFETIME_DAYS, LIST_LIMIT, require_member_read, target_of,
    team_of,
};
use crate::appointments::AppointmentId;
use crate::teams::TeamId;

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct ListInviteLinks {
    /// Team whose links to list. Exactly one of `team_id` and `appointment_id` is required.
    pub team_id: Option<TeamId>,
    /// Appointment whose links to list. Exactly one of `team_id` and `appointment_id` is
    /// required.
    pub appointment_id: Option<AppointmentId>,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct InviteLinkEntry {
    pub id: InviteLinkId,
    /// `team` or `appointment`.
    pub kind: String,
    /// Display name of the creator, if the person has one.
    pub created_by: Option<String>,
    /// RFC 3339, UTC.
    pub created_at: String,
    /// When the link stops working (RFC 3339, UTC); null if the appointment has no end.
    pub expires_at: Option<String>,
    /// `active`, `expired` or `revoked`; revoked wins over expired.
    pub state: String,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct InviteLinksListed {
    pub links: Vec<InviteLinkEntry>,
}

pub struct InviteLinkList;

impl Operation for InviteLinkList {
    type Params = ListInviteLinks;
    type Output = InviteLinksListed;
    const NAME: &'static str = "invite_link.list";
    const DESCRIPTION: &'static str = "Lists the invite links of a team (`team_id`) or an appointment (`appointment_id`), exactly one of them, newest first, at most 100. Never contains the token. Only members of the team (directly or through a sub-team) may list; non-members, guests, unknown and deleted targets all get the same `not_found`.";
    const MODE: Mode = Mode::Read;

    fn scope(_: &ListInviteLinks) -> Scope {
        Scope::Authenticated
    }

    async fn run(
        ctx: &mut Context<'_>,
        params: ListInviteLinks,
    ) -> Result<InviteLinksListed, Error> {
        let target = target_of(params.team_id, params.appointment_id)?;
        let team = team_of(ctx.db(), target).await?;
        require_member_read(ctx, team).await?;

        let (team_id, appointment_id) = match target {
            InviteLinkTarget::Team(team) => (Some(team.uuid()), None),
            InviteLinkTarget::Appointment(appointment) => (None, Some(appointment.uuid())),
        };
        let lifetime_hours = LINK_LIFETIME_DAYS * 24;
        let rows = sqlx::query!(
            r#"SELECT l.id, l.kind, p.display_name AS created_by,
                      (extract(epoch FROM l.created_at) * 1000000)::bigint AS "created_micros!",
                      (extract(epoch FROM COALESCE(l.expires_at,
                              a.ends_at + $4::bigint * interval '1 hour')) * 1000000)::bigint
                          AS expires_micros,
                      CASE WHEN l.revoked_at IS NOT NULL THEN 'revoked'
                           WHEN COALESCE(l.expires_at,
                                         a.ends_at + $4::bigint * interval '1 hour') > now()
                           THEN 'active'
                           ELSE 'expired' END AS "state!"
               FROM invite_link l
               JOIN person p ON p.id = l.created_by
               LEFT JOIN appointment a ON a.id = l.appointment_id
               WHERE ($1::uuid IS NULL OR l.team_id = $1)
                 AND ($2::uuid IS NULL OR l.appointment_id = $2)
               ORDER BY l.created_at DESC, l.id
               LIMIT $3"#,
            team_id,
            appointment_id,
            LIST_LIMIT,
            lifetime_hours,
        )
        .fetch_all(ctx.db())
        .await?;
        let timestamp = |micros| {
            time::from_micros(micros)
                .map(|at| at.to_string())
                .map_err(|_| Error::new(ErrorCode::Internal))
        };
        let links = rows
            .into_iter()
            .map(|row| {
                Ok(InviteLinkEntry {
                    id: InviteLinkId::new(row.id),
                    kind: row.kind,
                    created_by: row.created_by,
                    created_at: timestamp(row.created_micros)?,
                    expires_at: row.expires_micros.map(timestamp).transpose()?,
                    state: row.state,
                })
            })
            .collect::<Result<Vec<_>, Error>>()?;
        Ok(InviteLinksListed { links })
    }
}
register_operation!(InviteLinkList);
