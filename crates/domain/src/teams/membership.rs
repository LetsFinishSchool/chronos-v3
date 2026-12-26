//! Die zentrale Mitgliedschaftsregel (M-002): Eine Person ist Mitglied eines Teams, wenn sie dort
//! eine eigene Zeile in `membership` hat. Die Mitgliedschaft wirkt nur auf dieses eine Team, nicht
//! auf Ober- oder Unter-Teams, auch nicht für Gäste. Ein Gast ist zudem nur Mitglied, solange der Link gilt,
//! über den er beigetreten ist: Widerruf oder Ablauf des Links lässt alle Mitgliedschaften seiner
//! Gäste sofort wirkungslos werden. Gelöschte Teams (#33) zählen nicht, außer in
//! [`is_member_including_deleted`].
//!
//! `is_member`, `is_member_including_deleted`, `teams_of` und `person_members_of` setzen dieselbe Regel in SQL um (für ein Team,
//! auch für gelöschte Teams, für alle Teams einer Person und für alle Personen eines Teams); wer
//! sie ändert, ändert alle.
//! Die Gültigkeit des Gast-Links gilt in `is_member` und `teams_of` über `counts_for`;
//! `person_members_of` kennt nur Personen.

use chronos_core::invite_links::{InviteLinkId, is_valid};
use chronos_core::{ActorKind, PersonId};
use sqlx::PgConnection;

use super::{DELETION_RETENTION_DAYS, Team, TeamId};
use uuid::Uuid;

/// Zählen die Mitgliedschaften dieser Person überhaupt? Für Personen und die Regel immer; für
/// einen Gast nur mit Gast-Sitzung und gültigem Link. Ein Gast ohne Gast-Sitzung (es gibt keine
/// Zeile, die ihn an einen Link bindet) zählt nicht.
async fn counts_for(connection: &mut PgConnection, person: PersonId) -> Result<bool, sqlx::Error> {
    let row = sqlx::query!(
        r#"SELECT person.kind AS "kind!", guest.link_id AS "link_id?"
           FROM person
           LEFT JOIN guest ON guest.person_id = person.id
           WHERE person.id = $1"#,
        person.uuid()
    )
    .fetch_optional(&mut *connection)
    .await?;
    match row {
        None => Ok(false),
        Some(row) if row.kind != ActorKind::Guest.as_db() => Ok(true),
        Some(row) => match row.link_id {
            Some(link) => is_valid(connection, InviteLinkId::new(link)).await,
            None => Ok(false),
        },
    }
}

/// Hat die Person eine eigene Zeile in `membership` für das Team? Ein unbekanntes oder
/// gelöschtes Team ergibt `false`.
pub async fn is_member(
    connection: &mut PgConnection,
    person: PersonId,
    team: TeamId,
) -> Result<bool, sqlx::Error> {
    if !counts_for(&mut *connection, person).await? {
        return Ok(false);
    }
    let found = sqlx::query_scalar!(
        r#"SELECT EXISTS (
               SELECT 1
               FROM membership
               JOIN team ON team.id = membership.team_id
               WHERE membership.person_id = $1 AND membership.team_id = $2
                 AND team.deleted_at IS NULL
           ) AS "member!""#,
        person.uuid(),
        team.uuid()
    )
    .fetch_one(connection)
    .await?;
    Ok(found)
}

/// Wie [`is_member`], aber auch für gelöschte Teams: Mitgliedschaften bleiben beim Löschen
/// bestehen (#33), wer ein Team löschen durfte, darf es wiederherstellen und in der Liste der
/// gelöschten Objekte sehen. Ein unbekanntes Team ergibt `false`.
pub async fn is_member_including_deleted(
    connection: &mut PgConnection,
    person: PersonId,
    team: TeamId,
) -> Result<bool, sqlx::Error> {
    if !counts_for(&mut *connection, person).await? {
        return Ok(false);
    }
    let found = sqlx::query_scalar!(
        r#"SELECT EXISTS (
               SELECT 1 FROM membership
               WHERE membership.person_id = $1 AND membership.team_id = $2
           ) AS "member!""#,
        person.uuid(),
        team.uuid()
    )
    .fetch_one(connection)
    .await?;
    Ok(found)
}

/// Ein gelöschtes Team innerhalb der Aufbewahrungsfrist, wie [`lock_deleted_team`] es liefert.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LockedDeletedTeam {
    pub name: String,
    pub parent_team_id: Option<TeamId>,
    /// Kennung der Löschung, die das Team (und seinen Ast) erfasst hat.
    pub deletion_group_id: Uuid,
}

/// Sperrt (`FOR UPDATE`) das gelöschte Team, wenn die Person nach
/// [`is_member_including_deleted`] Mitglied ist und die Frist von [`DELETION_RETENTION_DAYS`]
/// Tagen noch läuft (die Datenbank entscheidet die Zeit). Lebende, abgelaufene und unbekannte
/// Teams und Nichtmitglieder ergeben `None`. Die Sperre kommt nach der Prüfung, damit ein
/// Nichtmitglied nicht wartet; nach der Sperre wird die Mitgliedschaft erneut geprüft (wie bei
/// [`lock_member_team`], `team.remove_member` hält dieselbe Sperre). Wer an der Sperre wartete,
/// sieht danach den neuen Zustand, ein gleichzeitig wiederhergestelltes Team ergibt `None`.
pub async fn lock_deleted_team(
    connection: &mut PgConnection,
    person: PersonId,
    team: TeamId,
) -> Result<Option<LockedDeletedTeam>, sqlx::Error> {
    if !is_member_including_deleted(&mut *connection, person, team).await? {
        return Ok(None);
    }
    let row = sqlx::query!(
        r#"SELECT name, parent_team_id, deletion_group_id AS "deletion_group_id!"
           FROM team
           WHERE id = $1 AND deleted_at IS NOT NULL
             AND deleted_at >= now() - make_interval(days => $2)
           FOR UPDATE"#,
        team.uuid(),
        DELETION_RETENTION_DAYS
    )
    .fetch_optional(&mut *connection)
    .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    if !is_member_including_deleted(connection, person, team).await? {
        return Ok(None);
    }
    Ok(Some(LockedDeletedTeam {
        name: row.name,
        parent_team_id: row.parent_team_id.map(TeamId::new),
        deletion_group_id: row.deletion_group_id,
    }))
}

/// Alle Personen der Art `person` (keine Gäste und Regeln), für die [`is_member`] beim Team gilt,
/// nach Kennung sortiert. Ein unbekanntes oder gelöschtes Team hat keine.
pub async fn person_members_of(
    connection: &mut PgConnection,
    team: TeamId,
) -> Result<Vec<PersonId>, sqlx::Error> {
    let rows = sqlx::query_scalar!(
        r#"SELECT membership.person_id AS "person_id!"
           FROM membership
           JOIN team ON team.id = membership.team_id
           JOIN person ON person.id = membership.person_id
           WHERE membership.team_id = $1 AND team.deleted_at IS NULL AND person.kind = 'person'
           ORDER BY 1"#,
        team.uuid()
    )
    .fetch_all(connection)
    .await?;
    Ok(rows.into_iter().map(PersonId::new).collect())
}

/// Liefert den Namen des Teams, wenn die Person Mitglied ist (siehe [`is_member`]), und sperrt
/// die Zeile des Teams bis zum Ende der Transaktion: Gleichzeitiges Umbenennen würde sonst
/// einen falschen Vorher-Zustand festhalten. Die Sperre kommt erst nach der Prüfung, damit ein
/// Nichtmitglied keine Sperre hält und nicht an einer fremden Umbenennung wartet; nach der
/// Sperre wird die Mitgliedschaft erneut geprüft.
pub async fn lock_member_team(
    connection: &mut PgConnection,
    person: PersonId,
    team: TeamId,
) -> Result<Option<String>, sqlx::Error> {
    if !is_member(&mut *connection, person, team).await? {
        return Ok(None);
    }
    let name = sqlx::query_scalar!(
        "SELECT name FROM team WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
        team.uuid()
    )
    .fetch_optional(&mut *connection)
    .await?;
    // Wer auf die Sperre gewartet hat, kann inzwischen entfernt worden sein (`team.remove_member`
    // hält dieselbe Sperre); die Prüfung vor der Sperre reicht dann nicht.
    if name.is_some() && !is_member(connection, person, team).await? {
        return Ok(None);
    }
    Ok(name)
}

/// Wie [`lock_member_team`], aber mit einer geteilten Sperre (`FOR SHARE`) und ohne den Namen:
/// Für Aufrufer, die unter dem Team etwas anlegen. Gleichzeitiges Anlegen blockiert sich so
/// nicht, ein gleichzeitiges Löschen des Teams (`delete_team_tree`) aber wartet, und die Prüfung
/// sieht danach `deleted_at` und liefert `false`. Ohne die Sperre entstünde ein lebendes
/// Unter-Team unter einem gelöschten Team.
pub async fn lock_member_team_shared(
    connection: &mut PgConnection,
    person: PersonId,
    team: TeamId,
) -> Result<bool, sqlx::Error> {
    if !is_member(&mut *connection, person, team).await? {
        return Ok(false);
    }
    let locked = sqlx::query_scalar!(
        "SELECT id FROM team WHERE id = $1 AND deleted_at IS NULL FOR SHARE OF team",
        team.uuid()
    )
    .fetch_optional(connection)
    .await?;
    Ok(locked.is_some())
}

/// Teams, in denen die Person Mitglied ist (siehe [`is_member`]), jedes einmal, nach Name
/// sortiert (bei gleichem Namen nach Kennung).
pub async fn teams_of(
    connection: &mut PgConnection,
    person: PersonId,
) -> Result<Vec<Team>, sqlx::Error> {
    if !counts_for(&mut *connection, person).await? {
        return Ok(Vec::new());
    }
    let rows = sqlx::query!(
        r#"SELECT team.id, team.name, team.parent_team_id
           FROM membership
           JOIN team ON team.id = membership.team_id
           WHERE membership.person_id = $1 AND team.deleted_at IS NULL
           ORDER BY team.name, team.id"#,
        person.uuid()
    )
    .fetch_all(connection)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| Team {
            id: TeamId::new(row.id),
            name: row.name,
            parent_team_id: row.parent_team_id.map(TeamId::new),
        })
        .collect())
}
