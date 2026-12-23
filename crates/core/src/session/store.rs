//! Speicher der Sitzungen (ADR-008 Abschnitt 1, #156).
//!
//! Die Uhr wird übergeben, damit Tests nicht warten müssen. Zeitpunkte gehen als Mikrosekunden
//! seit der Unix-Epoche an PostgreSQL, weil `sqlx` hier keinen Zeittyp der Standardbibliothek
//! kennt und der Fachkern keine zweite Zeitbibliothek einführen soll (ADR-012).

use std::fmt;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use sqlx::PgPool;
use uuid::Uuid;

use super::keys::{CryptoError, SessionKeys};
use super::refresh::RefreshClaim;
use super::token::SessionToken;
use crate::accounts::find_or_create_by_subject;
use crate::actor::{PersonId, Principal};

/// Leerlauf, nach dem eine Sitzung abläuft. Eine Höchstdauer gibt es nicht (ADR-008).
pub const IDLE_TIMEOUT: Duration = Duration::from_secs(30 * 24 * 60 * 60);

/// So selten wird `last_seen_at` höchstens fortgeschrieben, damit nicht jede Anfrage schreibt.
pub const LAST_SEEN_RESOLUTION: Duration = Duration::from_secs(60 * 60);

/// Name der Rolle, die jemanden zum Betreiber macht, wenn `CHRONOS_OPERATOR_ROLE` nichts anderes
/// bestimmt.
pub const DEFAULT_OPERATOR_ROLE: &str = "chronos-operator";

/// Abstand bis zur ersten Erneuerung beim Keycloak (Heartbeat, ADR-008).
pub const REFRESH_INTERVAL: Duration = Duration::from_secs(6 * 60 * 60);

#[derive(Debug)]
pub enum SessionError {
    Database(sqlx::Error),
    Crypto(CryptoError),
    NoRandomness,
    /// Der Zeitpunkt liegt vor 1970 oder zu weit in der Zukunft für die Datenbank.
    TimeOutOfRange,
}

impl fmt::Display for SessionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Database(error) => write!(f, "session storage failed: {error}"),
            Self::Crypto(error) => write!(f, "refresh token crypto failed: {error}"),
            Self::NoRandomness => f.write_str("no randomness from the operating system"),
            Self::TimeOutOfRange => f.write_str("time is out of the supported range"),
        }
    }
}

impl std::error::Error for SessionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Database(error) => Some(error),
            Self::Crypto(error) => Some(error),
            Self::NoRandomness | Self::TimeOutOfRange => None,
        }
    }
}

impl From<sqlx::Error> for SessionError {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(error)
    }
}

impl From<CryptoError> for SessionError {
    fn from(error: CryptoError) -> Self {
        Self::Crypto(error)
    }
}

pub(super) fn micros(time: SystemTime) -> Result<i64, SessionError> {
    let since_epoch = time
        .duration_since(UNIX_EPOCH)
        .map_err(|_| SessionError::TimeOutOfRange)?;
    i64::try_from(since_epoch.as_micros()).map_err(|_| SessionError::TimeOutOfRange)
}

pub(super) fn micros_of(duration: Duration) -> Result<i64, SessionError> {
    i64::try_from(duration.as_micros()).map_err(|_| SessionError::TimeOutOfRange)
}

type SealedIdTokenRow = (Option<Vec<u8>>, Option<Vec<u8>>, String);

#[derive(Clone)]
pub struct SessionStore {
    pub(super) pool: PgPool,
    pub(super) keys: SessionKeys,
}

impl SessionStore {
    pub fn new(pool: PgPool, keys: SessionKeys) -> Self {
        Self { pool, keys }
    }

    /// Legt eine Sitzung ohne Betreiber-Merkmal an. Gespeichert werden nur der Hash des Tokens
    /// und das verschlüsselte Refresh-Token.
    pub async fn create(
        &self,
        person: PersonId,
        oidc_session_id: Option<&str>,
        refresh_token: &str,
        id_token: Option<&str>,
        now: SystemTime,
    ) -> Result<SessionToken, SessionError> {
        self.insert(person, false, oidc_session_id, refresh_token, id_token, now)
            .await
    }

    async fn insert(
        &self,
        person: PersonId,
        operator: bool,
        oidc_session_id: Option<&str>,
        refresh_token: &str,
        id_token: Option<&str>,
        now: SystemTime,
    ) -> Result<SessionToken, SessionError> {
        let token = SessionToken::generate().map_err(|_| SessionError::NoRandomness)?;
        let hash = token.hash();
        let sealed = self.keys.seal(refresh_token.as_bytes(), &hash)?;
        let sealed_id_token = id_token
            .map(|id_token| self.keys.seal(id_token.as_bytes(), &hash))
            .transpose()?;
        let now = micros(now)?;
        let next_refresh = now.saturating_add(micros_of(REFRESH_INTERVAL)?);
        sqlx::query(
            "INSERT INTO session (token_hash, person_id, oidc_session_id, \
                 refresh_token_ciphertext, refresh_token_nonce, key_id, \
                 created_at, last_seen_at, next_refresh_at, operator, \
                 id_token_ciphertext, id_token_nonce) \
             VALUES ($1, $2, $3, $4, $5, $6, \
                 'epoch'::timestamptz + $7 * interval '1 microsecond', \
                 'epoch'::timestamptz + $7 * interval '1 microsecond', \
                 'epoch'::timestamptz + $8 * interval '1 microsecond', $9, $10, $11)",
        )
        .bind(hash.as_slice())
        .bind(person.uuid())
        .bind(oidc_session_id)
        .bind(sealed.ciphertext)
        .bind(sealed.nonce.as_slice())
        .bind(sealed.key_id)
        .bind(now)
        .bind(next_refresh)
        .bind(operator)
        .bind(
            sealed_id_token
                .as_ref()
                .map(|sealed| sealed.ciphertext.as_slice()),
        )
        .bind(
            sealed_id_token
                .as_ref()
                .map(|sealed| sealed.nonce.as_slice()),
        )
        .execute(&self.pool)
        .await?;
        Ok(token)
    }

    /// Beendet die Anmeldung beim Identitätsdienst: ordnet `subject` seiner Person zu (legt sie
    /// beim ersten Mal an) und beginnt deren Sitzung. Eine zweite Anmeldung derselben Kennung
    /// ergibt dieselbe Person mit einer weiteren Sitzung. `display_name` belegt den Namen der
    /// Person vor, solange sie keinen hat (siehe `find_or_create_by_subject`). `operator` ist das
    /// Merkmal der Sitzung, nicht der Person: Es stammt aus der Rolle bei dieser Anmeldung.
    /// `id_token` wird verschlüsselt abgelegt (für `id_token_hint` beim Logout).
    #[expect(
        clippy::too_many_arguments,
        reason = "Signatur laut Ticket #381: das ID-Token kommt neben dem Refresh-Token dazu"
    )]
    pub async fn sign_in(
        &self,
        subject: &str,
        display_name: Option<&str>,
        operator: bool,
        oidc_session_id: Option<&str>,
        refresh_token: &str,
        id_token: Option<&str>,
        now: SystemTime,
    ) -> Result<SessionToken, SessionError> {
        let person = {
            let mut conn = self.pool.acquire().await?;
            find_or_create_by_subject(&mut conn, subject, display_name).await?
        };
        self.insert(
            person,
            operator,
            oidc_session_id,
            refresh_token,
            id_token,
            now,
        )
        .await
    }

    /// Entschlüsseltes ID-Token der Sitzung. `None` bei unbekannter Sitzung oder wenn keines
    /// gespeichert ist (Sitzungen von vor #381). Der Wert darf nie geloggt werden.
    pub async fn id_token(&self, token: &SessionToken) -> Result<Option<String>, SessionError> {
        let hash = token.hash();
        let row: Option<SealedIdTokenRow> = sqlx::query_as(
            "SELECT id_token_ciphertext, id_token_nonce, key_id \
             FROM session WHERE token_hash = $1",
        )
        .bind(hash.as_slice())
        .fetch_optional(&self.pool)
        .await?;
        let Some((Some(ciphertext), Some(nonce), key_id)) = row else {
            return Ok(None);
        };
        let plain = self.keys.open(&key_id, &nonce, &ciphertext, &hash)?;
        String::from_utf8(plain)
            .map(Some)
            .map_err(|_| SessionError::Crypto(CryptoError::Rejected))
    }

    /// Liefert den Principal zur Sitzung. Unbekannte, beendete und im Leerlauf abgelaufene
    /// Sitzungen ergeben `None`. `last_seen_at` wird höchstens einmal je Stunde fortgeschrieben.
    pub async fn resolve(
        &self,
        token: &SessionToken,
        now: SystemTime,
    ) -> Result<Option<Principal>, SessionError> {
        let hash = token.hash();
        let now = micros(now)?;
        let idle_cutoff = now.saturating_sub(micros_of(IDLE_TIMEOUT)?);
        let write_cutoff = now.saturating_sub(micros_of(LAST_SEEN_RESOLUTION)?);
        let row: Option<(Uuid, bool, bool)> = sqlx::query_as(
            "SELECT s.person_id, \
                 s.last_seen_at < 'epoch'::timestamptz + $3 * interval '1 microsecond', \
                 s.operator \
             FROM session s JOIN person p ON p.id = s.person_id AND p.kind = 'person' \
             WHERE s.token_hash = $1 \
               AND s.last_seen_at > 'epoch'::timestamptz + $2 * interval '1 microsecond'",
        )
        .bind(hash.as_slice())
        .bind(idle_cutoff)
        .bind(write_cutoff)
        .fetch_optional(&self.pool)
        .await?;
        let Some((person, needs_update, operator)) = row else {
            return Ok(None);
        };
        if needs_update {
            sqlx::query(
                "UPDATE session SET last_seen_at = 'epoch'::timestamptz + $2 * interval '1 microsecond' \
                 WHERE token_hash = $1 \
                   AND last_seen_at < 'epoch'::timestamptz + $2 * interval '1 microsecond'",
            )
            .bind(hash.as_slice())
            .bind(now)
            .execute(&self.pool)
            .await?;
        }
        let person = PersonId::new(person);
        Ok(Some(if operator {
            Principal::operator(person)
        } else {
            Principal::person(person)
        }))
    }

    /// Beendet die Sitzung. Idempotent.
    pub async fn end(&self, token: &SessionToken) -> Result<(), SessionError> {
        sqlx::query("DELETE FROM session WHERE token_hash = $1")
            .bind(token.hash().as_slice())
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// Back-Channel-Logout mit `sid`. Gibt die Zahl der beendeten Sitzungen zurück; idempotent.
    pub async fn end_by_oidc_session(&self, oidc_session_id: &str) -> Result<u64, SessionError> {
        let result = sqlx::query("DELETE FROM session WHERE oidc_session_id = $1")
            .bind(oidc_session_id)
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected())
    }

    /// Back-Channel-Logout mit `sub`. Gibt die Zahl der beendeten Sitzungen zurück; idempotent.
    pub async fn end_by_subject(&self, subject: &str) -> Result<u64, SessionError> {
        let result = sqlx::query(
            "DELETE FROM session USING person \
             WHERE person.id = session.person_id AND person.oidc_subject = $1",
        )
        .bind(subject)
        .execute(&self.pool)
        .await?;
        Ok(result.rows_affected())
    }

    /// Löscht im Leerlauf abgelaufene Sitzungen. Der Aufruf aus dem Worker kommt mit #33.
    pub async fn delete_expired(&self, now: SystemTime) -> Result<u64, SessionError> {
        let idle_cutoff = micros(now)?.saturating_sub(micros_of(IDLE_TIMEOUT)?);
        let result = sqlx::query(
            "DELETE FROM session \
             WHERE last_seen_at <= 'epoch'::timestamptz + $1 * interval '1 microsecond'",
        )
        .bind(idle_cutoff)
        .execute(&self.pool)
        .await?;
        Ok(result.rows_affected())
    }

    /// Beansprucht die Sitzung mit der ältesten fälligen Erneuerung (Heartbeat, #159). Die Zeile
    /// bleibt bis zum Ende des Anspruchs gesperrt, auch gegenüber anderen Instanzen; gesperrte
    /// Zeilen werden übersprungen. Im Leerlauf abgelaufene Sitzungen werden nie beansprucht.
    ///
    /// Die Sperre blockiert in dieser Zeit `resolve` (stündliches Fortschreiben), `end` und die
    /// Logout-Funktionen für diese Sitzung und belegt eine Verbindung des Pools. Der Heartbeat
    /// begrenzt deshalb die Dauer des Keycloak-Aufrufs (#159).
    pub async fn claim_due_for_refresh(
        &self,
        now: SystemTime,
    ) -> Result<Option<RefreshClaim>, SessionError> {
        RefreshClaim::claim(self, now).await
    }
}
