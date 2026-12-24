//! Speicher der Gäste. Alle Zeitentscheidungen trifft die Datenbank (`now()`), die Gültigkeit
//! des Links allein `invite_links` (#443).

use std::fmt;

use sqlx::PgPool;
use uuid::Uuid;

use super::token::GuestToken;
use crate::actor::{PersonId, Principal};
use crate::error::Error;
use crate::invite_links::{InviteLink, InviteLinkId, InviteLinkTarget, find_valid_by_id, is_valid};
use crate::person_name::validate_person_name;

/// Name des Eingabefelds im `validation_error`.
const NAME_FIELD: &str = "name";

#[derive(Debug)]
pub enum GuestError {
    Database(sqlx::Error),
    NoRandomness,
    /// Der Name verletzt die Namensregel (`validation_error` am Feld `name`).
    Validation(Error),
    /// Der Link gilt nicht (mehr): widerrufen, abgelaufen oder das Ziel ist gelöscht.
    LinkInvalid,
}

impl fmt::Display for GuestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Database(error) => write!(f, "guest storage failed: {error}"),
            Self::NoRandomness => f.write_str("no randomness from the operating system"),
            Self::Validation(error) => write!(f, "invalid guest name: {error}"),
            Self::LinkInvalid => f.write_str("invite link is not valid"),
        }
    }
}

impl std::error::Error for GuestError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Database(error) => Some(error),
            Self::Validation(error) => Some(error),
            Self::NoRandomness | Self::LinkInvalid => None,
        }
    }
}

impl From<sqlx::Error> for GuestError {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(error)
    }
}

fn generate() -> Result<GuestToken, GuestError> {
    GuestToken::generate().map_err(|_| GuestError::NoRandomness)
}

#[derive(Clone)]
pub struct GuestStore {
    pool: PgPool,
}

impl GuestStore {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Legt Gast-Person, Gast-Sitzung und bei einem Team-Link die Mitgliedschaft in genau diesem
    /// Team in einer Transaktion an. Ein Termin-Link macht den Gast nicht zum Mitglied. Gäste
    /// mit gleichem Namen bleiben verschiedene Personen. Gibt `(Cookie-Token, Rückkehr-Token)`
    /// zurück; beide sind danach nirgends mehr im Klartext verfügbar.
    pub async fn join(
        &self,
        link: &InviteLink,
        name: &str,
    ) -> Result<(GuestToken, GuestToken), GuestError> {
        let name = validate_person_name(name, NAME_FIELD).map_err(GuestError::Validation)?;
        let cookie = generate()?;
        let return_token = generate()?;
        let mut tx = self.pool.begin().await?;
        // Gültigkeit und Ziel kommen aus der Datenbank, nicht aus dem Wert des Aufrufers: Der
        // Link kann zwischen `find_valid` und `join` widerrufen worden sein, und `link.target`
        // ist beschreibbar, würde den Gast sonst in ein beliebiges Team bringen.
        let Some(link) = find_valid_by_id(&mut tx, link.id).await? else {
            return Err(GuestError::LinkInvalid);
        };
        let person: Uuid = sqlx::query_scalar(
            "INSERT INTO person (kind, display_name) VALUES ('guest', $1) RETURNING id",
        )
        .bind(name)
        .fetch_one(&mut *tx)
        .await?;
        sqlx::query(
            "INSERT INTO guest (person_id, link_id, session_hash, return_hash) \
             VALUES ($1, $2, $3, $4)",
        )
        .bind(person)
        .bind(link.id.uuid())
        .bind(cookie.hash().as_slice())
        .bind(return_token.hash().as_slice())
        .execute(&mut *tx)
        .await?;
        if let InviteLinkTarget::Team(team) = link.target {
            sqlx::query("INSERT INTO membership (person_id, team_id) VALUES ($1, $2)")
                .bind(person)
                .bind(team)
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        Ok((cookie, return_token))
    }

    /// Der Gast-Principal zum Cookie-Token. Unbekannte Token und Gäste, deren Link widerrufen,
    /// abgelaufen oder dessen Ziel gelöscht ist, ergeben dieselbe Antwort `None`. Die
    /// Gültigkeit des Links wird bei **jedem** Aufruf geprüft; `last_seen_at` wird fortgeschrieben.
    pub async fn resolve(&self, cookie: &GuestToken) -> Result<Option<Principal>, GuestError> {
        let mut tx = self.pool.begin().await?;
        let row: Option<(Uuid, Uuid)> = sqlx::query_as(
            "SELECT g.person_id, g.link_id FROM guest g \
             JOIN person p ON p.id = g.person_id AND p.kind = 'guest' \
             WHERE g.session_hash = $1",
        )
        .bind(cookie.hash().as_slice())
        .fetch_optional(&mut *tx)
        .await?;
        let Some((person, link)) = row else {
            return Ok(None);
        };
        let link = InviteLinkId::new(link);
        if !is_valid(&mut tx, link).await? {
            return Ok(None);
        }
        sqlx::query("UPDATE guest SET last_seen_at = now() WHERE person_id = $1")
            .bind(person)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(Some(Principal::guest_of_link(PersonId::new(person), link)))
    }

    /// Tauscht den Rückkehr-Token gegen ein neues Cookie-Token; das alte Cookie-Token gilt
    /// danach nicht mehr. Der Rückkehr-Token selbst bleibt gültig. `None` bei unbekanntem
    /// Token und bei ungültigem Link.
    pub async fn exchange_return(
        &self,
        return_token: &GuestToken,
    ) -> Result<Option<GuestToken>, GuestError> {
        let mut tx = self.pool.begin().await?;
        let row: Option<(Uuid, Uuid)> = sqlx::query_as(
            "SELECT person_id, link_id FROM guest WHERE return_hash = $1 FOR UPDATE",
        )
        .bind(return_token.hash().as_slice())
        .fetch_optional(&mut *tx)
        .await?;
        let Some((person, link)) = row else {
            return Ok(None);
        };
        if !is_valid(&mut tx, InviteLinkId::new(link)).await? {
            return Ok(None);
        }
        let cookie = generate()?;
        sqlx::query(
            "UPDATE guest SET session_hash = $2, last_seen_at = now() WHERE person_id = $1",
        )
        .bind(person)
        .bind(cookie.hash().as_slice())
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(Some(cookie))
    }

    /// Erzeugt einen neuen Rückkehr-Token für den Gast; der alte gilt danach nicht mehr. `None`
    /// für Personen ohne Gast-Sitzung und bei ungültigem Link.
    pub async fn rotate_return(&self, person: PersonId) -> Result<Option<GuestToken>, GuestError> {
        let mut tx = self.pool.begin().await?;
        let link: Option<Uuid> =
            sqlx::query_scalar("SELECT link_id FROM guest WHERE person_id = $1 FOR UPDATE")
                .bind(person.uuid())
                .fetch_optional(&mut *tx)
                .await?;
        let Some(link) = link else {
            return Ok(None);
        };
        if !is_valid(&mut tx, InviteLinkId::new(link)).await? {
            return Ok(None);
        }
        let return_token = generate()?;
        sqlx::query("UPDATE guest SET return_hash = $2 WHERE person_id = $1")
            .bind(person.uuid())
            .bind(return_token.hash().as_slice())
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(Some(return_token))
    }
}
