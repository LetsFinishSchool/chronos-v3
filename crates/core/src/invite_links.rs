//! Einladungslinks: Termin-Gastlink und Team-Link (K-002, ADR-008). Hier steht die Gültigkeit
//! an einer Stelle; Erzeugen und Widerrufen folgen in `chronos-domain`, die Gast-Sitzung
//! (`guest`) und die Mitgliedschaftsregel prüfen nur über [`find_valid`] und [`is_valid`].
//!
//! Das Modul liegt in `core`, weil `Principal` und `GuestStore` die Link-Kennung und die
//! Gültigkeit brauchen und `core` von keinem Workspace-Crate abhängen darf. Die Ziele tragen
//! deshalb nackte Kennungen statt der Typen `TeamId` und `AppointmentId` aus `domain`.

use std::time::Duration;

use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::actor::PersonId;
use crate::invite_token::InviteToken;
use crate::schema::JsonSchema;
use crate::time::{self, Timestamp};

/// So viele Tage nach dem Terminende gilt ein Termin-Link; ein Team-Link bekommt dieselbe Dauer
/// ab Anlage beim Erzeugen in `expires_at`.
pub const LINK_LIFETIME_DAYS: i64 = 30;

/// Identifier of an invite link.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
#[schemars(crate = "crate::schema::schemars")]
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
    /// Team-Link (Kennung des Teams): Beitritt mit Konto oder als Gast.
    Team(Uuid),
    /// Termin-Gastlink (Kennung des Termins): Zugang zur Terminseite ohne Mitgliedschaft.
    Appointment(Uuid),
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

/// Der Link zur Kennung, wenn er jetzt gilt. Für Aufrufer, die Ziel und Gültigkeit aus der
/// Datenbank lesen müssen statt aus einem Wert, den ihnen jemand gegeben hat.
pub async fn find_valid_by_id(
    connection: &mut PgConnection,
    link: InviteLinkId,
) -> Result<Option<InviteLink>, sqlx::Error> {
    find(connection, None, Some(link.uuid()), None).await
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

/// Wie lange der Link noch gilt, allein nach seinem Ablaufdatum (Team-Link: `expires_at`,
/// Termin-Link: Terminende plus [`LINK_LIFETIME_DAYS`]); Widerruf und gelöschte Ziele zählen
/// nicht, das prüft [`find_valid`]. `None` für eine unbekannte Kennung und für einen Termin ohne
/// Ende. Ein Cookie darf nicht länger leben als der Link.
pub async fn remaining_lifetime(
    connection: &mut PgConnection,
    link: InviteLinkId,
) -> Result<Option<Duration>, sqlx::Error> {
    let lifetime_hours = LINK_LIFETIME_DAYS * 24;
    let seconds: Option<i64> = sqlx::query_scalar(
        "SELECT floor(extract(epoch FROM (CASE l.kind \
                    WHEN 'team' THEN l.expires_at \
                    ELSE a.ends_at + $2::bigint * interval '1 hour' END) - now()))::bigint \
         FROM invite_link l LEFT JOIN appointment a ON a.id = l.appointment_id \
         WHERE l.id = $1",
    )
    .bind(link.uuid())
    .bind(lifetime_hours)
    .fetch_optional(connection)
    .await?
    .flatten();
    Ok(seconds.map(|seconds| Duration::from_secs(u64::try_from(seconds).unwrap_or(0))))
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
            (Some(team), None) => InviteLinkTarget::Team(team),
            (None, Some(appointment)) => InviteLinkTarget::Appointment(appointment),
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
