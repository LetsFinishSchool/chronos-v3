//! Zuordnung von Keycloak-Personen zu Chronos-Konten (ADR-008 Abschnitt 1, #156).

use sqlx::PgConnection;
use uuid::Uuid;

use crate::actor::{ActorKind, PersonId};

/// Liefert die Person zur Keycloak-Kennung (`sub`) und legt sie beim ersten Login an.
///
/// Gleichzeitige Aufrufe mit derselben Kennung ergeben dieselbe Person: Der Unique-Index auf
/// `person.oidc_subject` entscheidet, der Verlierer liest die Zeile des Gewinners.
/// Anzeigename und Sprache kommen mit #30.
pub async fn find_or_create_by_subject(
    conn: &mut PgConnection,
    subject: &str,
) -> Result<PersonId, sqlx::Error> {
    let created: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO person (kind, oidc_subject) VALUES ($1, $2) \
         ON CONFLICT (oidc_subject) DO NOTHING RETURNING id",
    )
    .bind(ActorKind::Person.as_db())
    .bind(subject)
    .fetch_optional(&mut *conn)
    .await?;
    if let Some(id) = created {
        return Ok(PersonId::new(id));
    }
    let existing: Uuid = sqlx::query_scalar("SELECT id FROM person WHERE oidc_subject = $1")
        .bind(subject)
        .fetch_one(conn)
        .await?;
    Ok(PersonId::new(existing))
}
