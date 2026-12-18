//! Zuordnung von Keycloak-Personen zu Chronos-Konten (ADR-008 Abschnitt 1, #156).

use sqlx::PgConnection;
use uuid::Uuid;

use crate::actor::{ActorKind, PersonId};

/// Liefert die Person zur Keycloak-Kennung (`sub`) und legt sie beim ersten Login an.
///
/// Gleichzeitige Aufrufe mit derselben Kennung ergeben dieselbe Person: Der Unique-Index auf
/// `person.oidc_subject` entscheidet, der Verlierer liest die Zeile des Gewinners.
///
/// `display_name` ist nur eine Vorbelegung aus Keycloak: Er wird bei einer neuen Person
/// geschrieben und bei einer vorhandenen nur, solange ihr Name `NULL` ist. Ein gesetzter Name
/// wird nie überschrieben. Die Sprache folgt mit #308.
pub async fn find_or_create_by_subject(
    conn: &mut PgConnection,
    subject: &str,
    display_name: Option<&str>,
) -> Result<PersonId, sqlx::Error> {
    let created: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO person (kind, oidc_subject, display_name) VALUES ($1, $2, $3) \
         ON CONFLICT (oidc_subject) DO NOTHING RETURNING id",
    )
    .bind(ActorKind::Person.as_db())
    .bind(subject)
    .bind(display_name)
    .fetch_optional(&mut *conn)
    .await?;
    if let Some(id) = created {
        return Ok(PersonId::new(id));
    }
    if let Some(name) = display_name {
        sqlx::query(
            "UPDATE person SET display_name = $2 WHERE oidc_subject = $1 AND display_name IS NULL",
        )
        .bind(subject)
        .bind(name)
        .execute(&mut *conn)
        .await?;
    }
    let existing: Uuid = sqlx::query_scalar("SELECT id FROM person WHERE oidc_subject = $1")
        .bind(subject)
        .fetch_one(conn)
        .await?;
    Ok(PersonId::new(existing))
}
