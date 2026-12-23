//! Anspruch auf die Erneuerung einer Sitzung beim Keycloak (Heartbeat, ADR-008, #159).

use std::time::SystemTime;

use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::keys::{CryptoError, SessionKeys};
use super::store::{IDLE_TIMEOUT, SessionError, SessionStore, micros, micros_of};
use crate::actor::PersonId;

/// Hält die Zeile der Sitzung gesperrt (`FOR UPDATE SKIP LOCKED`), bis der Anspruch mit
/// [`store_refreshed`](Self::store_refreshed), [`mark_failed`](Self::mark_failed) oder
/// [`end`](Self::end) abgeschlossen oder verworfen wird. Wird er verworfen, bleibt die Zeile
/// unverändert und ist sofort wieder beanspruchbar.
pub struct RefreshClaim {
    transaction: Transaction<'static, Postgres>,
    keys: SessionKeys,
    token_hash: Vec<u8>,
    person: PersonId,
    oidc_session_id: Option<String>,
    refresh_failed_since: Option<SystemTime>,
    ciphertext: Vec<u8>,
    nonce: Vec<u8>,
    key_id: String,
    id_token: Option<(Vec<u8>, Vec<u8>)>,
}

impl RefreshClaim {
    pub(super) async fn claim(
        store: &SessionStore,
        now: SystemTime,
    ) -> Result<Option<Self>, SessionError> {
        let now = micros(now)?;
        let idle_cutoff = now.saturating_sub(micros_of(IDLE_TIMEOUT)?);
        let mut transaction = store.pool.begin().await?;
        let row: Option<ClaimRow> = sqlx::query_as(
            "SELECT token_hash, person_id, oidc_session_id, refresh_token_ciphertext, \
                 refresh_token_nonce, key_id, id_token_ciphertext, id_token_nonce, \
                 (extract(epoch FROM refresh_failed_since) * 1000000)::bigint \
             FROM session \
             WHERE next_refresh_at <= 'epoch'::timestamptz + $1 * interval '1 microsecond' \
               AND last_seen_at > 'epoch'::timestamptz + $2 * interval '1 microsecond' \
             ORDER BY next_refresh_at \
             LIMIT 1 \
             FOR UPDATE SKIP LOCKED",
        )
        .bind(now)
        .bind(idle_cutoff)
        .fetch_optional(&mut *transaction)
        .await?;
        let Some((
            token_hash,
            person,
            oidc_session_id,
            ciphertext,
            nonce,
            key_id,
            id_token_ciphertext,
            id_token_nonce,
            failed_since,
        )) = row
        else {
            return Ok(None);
        };
        Ok(Some(Self {
            transaction,
            keys: store.keys.clone(),
            token_hash,
            person: PersonId::new(person),
            oidc_session_id,
            refresh_failed_since: failed_since.map(from_micros),
            ciphertext,
            nonce,
            key_id,
            id_token: id_token_ciphertext.zip(id_token_nonce),
        }))
    }

    pub fn person(&self) -> PersonId {
        self.person
    }

    pub fn oidc_session_id(&self) -> Option<&str> {
        self.oidc_session_id.as_deref()
    }

    /// Beginn der laufenden Fehlschlagserie, falls es eine gibt.
    pub fn refresh_failed_since(&self) -> Option<SystemTime> {
        self.refresh_failed_since
    }

    /// Entschlüsselt das Refresh-Token. Schlägt das fehl (veränderte Zeile, entfernter
    /// Schlüssel), kann der Aufrufer die Sitzung mit [`end`](Self::end) beenden, statt dass
    /// sie die Warteschlange blockiert.
    pub fn refresh_token(&self) -> Result<String, CryptoError> {
        let plain = self.keys.open(
            &self.key_id,
            &self.nonce,
            &self.ciphertext,
            &self.token_hash,
        )?;
        String::from_utf8(plain).map_err(|_| CryptoError::Rejected)
    }

    /// Entschlüsselt das gespeicherte ID-Token; `Ok(None)`, wenn die Sitzung keines hat.
    pub fn id_token(&self) -> Result<Option<String>, CryptoError> {
        let Some((ciphertext, nonce)) = &self.id_token else {
            return Ok(None);
        };
        let plain = self
            .keys
            .open(&self.key_id, nonce, ciphertext, &self.token_hash)?;
        String::from_utf8(plain)
            .map(Some)
            .map_err(|_| CryptoError::Rejected)
    }

    /// Setzt das Betreiber-Merkmal der Sitzung. Wirksam mit dem Abschluss des Anspruchs, also
    /// zusammen mit dem rotierten Refresh-Token.
    pub async fn set_operator(&mut self, operator: bool) -> Result<(), SessionError> {
        sqlx::query("UPDATE session SET operator = $2 WHERE token_hash = $1")
            .bind(&self.token_hash)
            .bind(operator)
            .execute(&mut *self.transaction)
            .await?;
        Ok(())
    }

    /// Speichert das rotierte Refresh-Token (mit dem aktuellen Schlüssel), setzt die
    /// Fehlschlagserie zurück und gibt die Sperre frei. `new_id_token` ersetzt das gespeicherte
    /// ID-Token; bei `None` bleibt es erhalten und wird mit dem aktuellen Schlüssel neu
    /// verschlüsselt, weil beide Chiffrate eine `key_id` teilen. Ist das alte nicht mehr lesbar,
    /// entfällt es, damit das rotierte Refresh-Token nicht verloren geht.
    pub async fn store_refreshed(
        mut self,
        new_refresh_token: &str,
        new_id_token: Option<&str>,
        next_refresh_at: SystemTime,
    ) -> Result<(), SessionError> {
        let sealed = self
            .keys
            .seal(new_refresh_token.as_bytes(), &self.token_hash)?;
        let id_token_plain = match new_id_token {
            Some(id_token) => Some(id_token.to_owned()),
            None => self.id_token().ok().flatten(),
        };
        let sealed_id_token = id_token_plain
            .map(|id_token| self.keys.seal(id_token.as_bytes(), &self.token_hash))
            .transpose()?;
        sqlx::query(
            "UPDATE session SET refresh_token_ciphertext = $2, refresh_token_nonce = $3, \
                 key_id = $4, refresh_failed_since = NULL, \
                 next_refresh_at = 'epoch'::timestamptz + $5 * interval '1 microsecond', \
                 id_token_ciphertext = $6, id_token_nonce = $7 \
             WHERE token_hash = $1",
        )
        .bind(&self.token_hash)
        .bind(sealed.ciphertext)
        .bind(sealed.nonce.as_slice())
        .bind(sealed.key_id)
        .bind(micros(next_refresh_at)?)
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
        .execute(&mut *self.transaction)
        .await?;
        self.transaction.commit().await?;
        Ok(())
    }

    /// Vermerkt einen fehlgeschlagenen Versuch. `refresh_failed_since` wird nur beim ersten
    /// Fehler gesetzt; `next_refresh_at` ist der Zeitpunkt des nächsten Versuchs (Abstände
    /// legt der Heartbeat fest, #159).
    pub async fn mark_failed(
        mut self,
        now: SystemTime,
        next_refresh_at: SystemTime,
    ) -> Result<(), SessionError> {
        sqlx::query(
            "UPDATE session SET \
                 refresh_failed_since = COALESCE(refresh_failed_since, \
                     'epoch'::timestamptz + $2 * interval '1 microsecond'), \
                 next_refresh_at = 'epoch'::timestamptz + $3 * interval '1 microsecond' \
             WHERE token_hash = $1",
        )
        .bind(&self.token_hash)
        .bind(micros(now)?)
        .bind(micros(next_refresh_at)?)
        .execute(&mut *self.transaction)
        .await?;
        self.transaction.commit().await?;
        Ok(())
    }

    /// Beendet die Sitzung, etwa nach `invalid_grant`.
    pub async fn end(mut self) -> Result<(), SessionError> {
        sqlx::query("DELETE FROM session WHERE token_hash = $1")
            .bind(&self.token_hash)
            .execute(&mut *self.transaction)
            .await?;
        self.transaction.commit().await?;
        Ok(())
    }
}

type ClaimRow = (
    Vec<u8>,
    Uuid,
    Option<String>,
    Vec<u8>,
    Vec<u8>,
    String,
    Option<Vec<u8>>,
    Option<Vec<u8>>,
    Option<i64>,
);

fn from_micros(micros: i64) -> SystemTime {
    std::time::UNIX_EPOCH + std::time::Duration::from_micros(micros.max(0).unsigned_abs())
}
