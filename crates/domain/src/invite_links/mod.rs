//! Fachbereich „Einladungslinks“: Termin-Gastlink und Team-Link (K-002, ADR-008). Hier steht
//! die Gültigkeit an einer Stelle; Erzeugen und Widerrufen sowie die Gast-Sitzung folgen in
//! eigenen Tasks und prüfen nur über [`find_valid`] und [`is_valid`]. Erzeugen, Auflisten und
//! Widerrufen sind die Operationen `invite_link.create|list|revoke`.

use chronos_core::invite_token::InviteToken;
use chronos_core::schema::JsonSchema;
use chronos_core::time::{self, Timestamp};
use chronos_core::{ActorKind, Context, Error, ErrorCode, PersonId};
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::appointments::AppointmentId;
use crate::teams::{TeamId, is_member, lock_member_team_shared};

mod create;
mod list;
mod revoke;

pub use create::{CreateInviteLink, InviteLinkCreate, InviteLinkCreated};
pub use list::{InviteLinkEntry, InviteLinkList, InviteLinksListed, ListInviteLinks};
pub use revoke::{InviteLinkRevoke, InviteLinkRevoked, RevokeInviteLink};

/// Höchstzahl der Links, die `invite_link.list` zurückgibt.
pub const LIST_LIMIT: i64 = 100;

/// So viele Tage nach dem Terminende gilt ein Termin-Link; ein Team-Link bekommt dieselbe Dauer
/// ab Anlage beim Erzeugen in `expires_at`.
pub const LINK_LIFETIME_DAYS: i64 = 30;

/// Identifier of an invite link.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct InviteLinkId(Uuid);

impl InviteLinkId {
    pub const fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub const fn uuid(self) -> Uuid {
        self.0
    }
}

/// Wohin der Link einlädt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InviteLinkTarget {
    /// Team-Link: Beitritt mit Konto oder als Gast.
    Team(TeamId),
    /// Termin-Gastlink: Zugang zur Terminseite ohne Mitgliedschaft.
    Appointment(AppointmentId),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InviteLink {
    pub id: InviteLinkId,
    pub target: InviteLinkTarget,
    pub created_by: PersonId,
    pub created_at: Timestamp,
    /// Nur bei Team-Links; bei Termin-Links berechnet sich der Ablauf aus dem Terminende.
    pub expires_at: Option<Timestamp>,
}

/// Der Link zum Token, wenn er jetzt gilt: nicht widerrufen, nicht abgelaufen und das Ziel
/// lebt. Zeit ist die der Datenbank.
pub async fn find_valid(
    connection: &mut PgConnection,
    token: &InviteToken,
) -> Result<Option<InviteLink>, sqlx::Error> {
    find_valid_at(connection, token, None).await
}

/// Wie [`find_valid`], aber zu einem frei gewählten Zeitpunkt (`None`: jetzt).
pub async fn find_valid_at(
    connection: &mut PgConnection,
    token: &InviteToken,
    now: Option<Timestamp>,
) -> Result<Option<InviteLink>, sqlx::Error> {
    find(connection, Some(token.hash().as_slice()), None, now).await
}

/// Ob der Link jetzt gilt; für Gast-Sitzungen bei jedem Zugriff.
pub async fn is_valid(
    connection: &mut PgConnection,
    link: InviteLinkId,
) -> Result<bool, sqlx::Error> {
    is_valid_at(connection, link, None).await
}

/// Wie [`is_valid`], aber zu einem frei gewählten Zeitpunkt (`None`: jetzt).
pub async fn is_valid_at(
    connection: &mut PgConnection,
    link: InviteLinkId,
    now: Option<Timestamp>,
) -> Result<bool, sqlx::Error> {
    Ok(find(connection, None, Some(link.uuid()), now)
        .await?
        .is_some())
}

async fn find(
    connection: &mut PgConnection,
    token_hash: Option<&[u8]>,
    id: Option<Uuid>,
    now: Option<Timestamp>,
) -> Result<Option<InviteLink>, sqlx::Error> {
    // Stunden statt Tage: `interval '30 days'` rechnete in der Zeitzone der Sitzung und
    // verschöbe die Grenze bei einem Wechsel zwischen Sommer- und Winterzeit.
    let lifetime_hours = LINK_LIFETIME_DAYS * 24;
    let now_micros = now.map(time::micros);
    let row = sqlx::query_as!(
        Row,
        r#"SELECT l.id, l.team_id, l.appointment_id, l.created_by,
                  (extract(epoch FROM l.created_at) * 1000000)::bigint AS "created_at_micros!",
                  (extract(epoch FROM l.expires_at) * 1000000)::bigint AS expires_at_micros
           FROM invite_link l
           LEFT JOIN team t ON t.id = l.team_id
           LEFT JOIN appointment a ON a.id = l.appointment_id,
           LATERAL (SELECT COALESCE(
                        'epoch'::timestamptz + $3::bigint / 1000000 * interval '1 second'
                                             + $3::bigint % 1000000 * interval '1 microsecond',
                        now()) AS at) AS clock
           WHERE ($1::bytea IS NULL OR l.token_hash = $1)
             AND ($2::uuid IS NULL OR l.id = $2)
             AND ($1::bytea IS NOT NULL OR $2::uuid IS NOT NULL)
             AND l.revoked_at IS NULL
             AND CASE l.kind
                   WHEN 'team' THEN t.deleted_at IS NULL AND l.expires_at > clock.at
                   ELSE a.deleted_at IS NULL AND a.ends_at IS NOT NULL
                        AND a.ends_at + $4::bigint * interval '1 hour' > clock.at
                 END"#,
        token_hash,
        id,
        now_micros,
        lifetime_hours,
    )
    .fetch_optional(connection)
    .await?;
    row.map(Row::into_link).transpose()
}

struct Row {
    id: Uuid,
    team_id: Option<Uuid>,
    appointment_id: Option<Uuid>,
    created_by: Uuid,
    created_at_micros: i64,
    expires_at_micros: Option<i64>,
}

impl Row {
    fn into_link(self) -> Result<InviteLink, sqlx::Error> {
        let timestamp =
            |micros| time::from_micros(micros).map_err(|e| sqlx::Error::Decode(e.into()));
        let target = match (self.team_id, self.appointment_id) {
            (Some(team), None) => InviteLinkTarget::Team(TeamId::new(team)),
            (None, Some(appointment)) => {
                InviteLinkTarget::Appointment(AppointmentId::new(appointment))
            }
            _ => {
                return Err(sqlx::Error::Decode(
                    "invite link must have exactly one target".into(),
                ));
            }
        };
        Ok(InviteLink {
            id: InviteLinkId(self.id),
            target,
            created_by: PersonId::new(self.created_by),
            created_at: timestamp(self.created_at_micros)?,
            expires_at: self.expires_at_micros.map(timestamp).transpose()?,
        })
    }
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
