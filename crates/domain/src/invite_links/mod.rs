//! Fachbereich „Einladungslinks“: Termin-Gastlink und Team-Link (K-002, ADR-008), Erzeugen,
//! Auflisten und Widerrufen. Kennung, Gültigkeit (`find_valid`, `is_valid`) und der Link selbst
//! liegen in `chronos_core::invite_links`, weil `Principal` und `GuestStore` sie brauchen und
//! `core` von keinem Workspace-Crate abhängen darf.

use chronos_core::{ActorKind, Context, Error, ErrorCode};
use sqlx::PgConnection;

use crate::appointments::AppointmentId;
use crate::teams::{TeamId, is_member, lock_member_team_shared};

mod claim;
mod create;
mod list;
mod redeem;
mod revoke;

pub use chronos_core::invite_links::{
    InviteLinkId, LINK_LIFETIME_DAYS, find_valid, find_valid_at, is_valid, is_valid_at,
};
pub use claim::{ClaimGuest, GuestClaim, GuestClaimed};
pub use create::{CreateInviteLink, InviteLinkCreate, InviteLinkCreated};
pub use list::{InviteLinkEntry, InviteLinkList, InviteLinksListed, ListInviteLinks};
pub use redeem::{
    PreviewTeamLink, RedeemTeamLink, TeamLinkPreview, TeamLinkPreviewOperation, TeamLinkRedeem,
    TeamLinkRedeemed,
};
pub use revoke::{InviteLinkRevoke, InviteLinkRevoked, RevokeInviteLink};

/// Höchstzahl der Links, die `invite_link.list` zurückgibt.
pub const LIST_LIMIT: i64 = 100;

/// Wohin der Link einlädt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InviteLinkTarget {
    /// Team-Link: Beitritt mit Konto oder als Gast.
    Team(TeamId),
    /// Termin-Gastlink: Zugang zur Terminseite ohne Mitgliedschaft.
    Appointment(AppointmentId),
}

/// Das Ziel eines Aufrufs von `create` und `list` nach der Eingabe: genau eines von beidem.
pub(crate) fn target_of(
    team_id: Option<TeamId>,
    appointment_id: Option<AppointmentId>,
) -> Result<InviteLinkTarget, Error> {
    match (team_id, appointment_id) {
        (Some(team), None) => Ok(InviteLinkTarget::Team(team)),
        (None, Some(appointment)) => Ok(InviteLinkTarget::Appointment(appointment)),
        _ => Err(Error::new(ErrorCode::InvalidParams)),
    }
}

/// Das Team, dessen Mitglieder über das Ziel verfügen dürfen. Ein Termin zählt nur, solange er
/// nicht gelöscht ist; ein unbekanntes oder gelöschtes Ziel hat kein Team.
pub(crate) async fn team_of(
    connection: &mut PgConnection,
    target: InviteLinkTarget,
) -> Result<Option<TeamId>, sqlx::Error> {
    match target {
        InviteLinkTarget::Team(team) => Ok(Some(team)),
        InviteLinkTarget::Appointment(appointment) => Ok(sqlx::query_scalar!(
            "SELECT team_id FROM appointment WHERE id = $1 AND deleted_at IS NULL",
            appointment.uuid()
        )
        .fetch_optional(connection)
        .await?
        .map(TeamId::new)),
    }
}

/// Verlangt, dass die handelnde Person Mitglied des Ziel-Teams ist, und sperrt das Team geteilt
/// (Team vor Termin, wie in `response.set`). Gäste und Nichtmitglieder, unbekannte und gelöschte
/// Ziele sehen alle dasselbe `not_found`: Ein Gast hat zwar eine Zeile in `membership`, darf aber
/// keine Links verwalten (M-002).
pub(crate) async fn require_member(
    ctx: &mut Context<'_>,
    team: Option<TeamId>,
) -> Result<TeamId, Error> {
    let principal = ctx.principal();
    let team = team.ok_or_else(Error::not_found)?;
    if principal.kind() != ActorKind::Person
        || !lock_member_team_shared(ctx.db(), principal.id(), team).await?
    {
        return Err(Error::not_found());
    }
    Ok(team)
}

/// Wie [`require_member`], aber ohne Sperre, für lesende Operationen (eine Sperre bräuchte eine
/// schreibende Transaktion).
pub(crate) async fn require_member_read(
    ctx: &mut Context<'_>,
    team: Option<TeamId>,
) -> Result<TeamId, Error> {
    let principal = ctx.principal();
    let team = team.ok_or_else(Error::not_found)?;
    if principal.kind() != ActorKind::Person || !is_member(ctx.db(), principal.id(), team).await? {
        return Err(Error::not_found());
    }
    Ok(team)
}
