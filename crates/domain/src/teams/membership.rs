//! Die zentrale Mitgliedschaftsregel (M-002): Eine Person ist Mitglied eines Teams, wenn sie
//! dort oder in einem Unter-Team beliebiger Tiefe eine Zeile in `membership` hat. Ein Gast ist
//! nur Mitglied der Teams mit eigener Zeile, und nur solange der Link gilt, über den er
//! beigetreten ist: Widerruf oder Ablauf des Links lässt alle Mitgliedschaften seiner Gäste
//! sofort wirkungslos werden. Gelöschte Teams (#33) zählen nicht, auch nicht als
//! Weg: Eine Zeile in einem gelöschten Unter-Team macht niemanden zum Mitglied des Oberteams.
//!
//! `is_member`, `teams_of` und `members_of_inherited` setzen dieselbe Regel in SQL um (von oben
//! nach unten, von unten nach oben und für alle Personen eines Teams); wer sie ändert, ändert
//! alle und [`inherits_membership`]. Die Gültigkeit des Gast-Links gilt in `is_member` und
//! `teams_of` über [`counts_for`]; `members_of_inherited` kennt nur Personen.

use chronos_core::invite_links::{InviteLinkId, is_valid};
use chronos_core::{ActorKind, PersonId};
use sqlx::PgConnection;

use super::{Team, TeamId};

/// Gilt die Vererbung (und damit der Blick auf Unter-Teams) für diese Art von Akteur? Nur für
/// Personen; Gäste und Regeln sind nur Mitglied der Teams mit eigener Zeile.
pub(super) const fn inherits_membership(kind: ActorKind) -> bool {
    matches!(kind, ActorKind::Person)
}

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

/// Ist die Person Mitglied des Teams, direkt oder (bei Personen, nicht bei Gästen) über ein
/// Unter-Team? Ein unbekanntes oder gelöschtes Team ergibt `false`.
pub async fn is_member(
    connection: &mut PgConnection,
    person: PersonId,
    team: TeamId,
) -> Result<bool, sqlx::Error> {
    if !counts_for(&mut *connection, person).await? {
        return Ok(false);
    }
    // Die Rekursion steigt vom Team in die lebenden Unter-Teams, aber nur, wenn die Person
    // kein Gast ist; für Gäste besteht `scope` aus dem Team allein.
    let found = sqlx::query_scalar!(
        r#"WITH RECURSIVE scope (id) AS (
               SELECT id FROM team WHERE id = $1 AND deleted_at IS NULL
             UNION
               SELECT child.id
               FROM scope
               JOIN team child ON child.parent_team_id = scope.id
               WHERE child.deleted_at IS NULL
                 AND EXISTS (SELECT 1 FROM person WHERE person.id = $2 AND person.kind = 'person')
           )
           SELECT EXISTS (
               SELECT 1 FROM membership
               WHERE membership.person_id = $2 AND membership.team_id IN (SELECT id FROM scope)
           ) AS "member!""#,
        team.uuid(),
        person.uuid()
    )
    .fetch_one(connection)
    .await?;
    Ok(found)
}

/// Alle Personen der Art `person` (keine Gäste und Regeln), für die [`is_member`] beim Team gilt,
/// nach Kennung sortiert. Ein unbekanntes oder gelöschtes Team hat keine.
pub async fn members_of_inherited(
    connection: &mut PgConnection,
    team: TeamId,
) -> Result<Vec<PersonId>, sqlx::Error> {
    let rows = sqlx::query_scalar!(
        r#"WITH RECURSIVE scope (id) AS (
               SELECT id FROM team WHERE id = $1 AND deleted_at IS NULL
             UNION
               SELECT child.id
               FROM scope
               JOIN team child ON child.parent_team_id = scope.id
               WHERE child.deleted_at IS NULL
           )
           SELECT DISTINCT membership.person_id AS "person_id!"
           FROM membership
           JOIN person ON person.id = membership.person_id
           WHERE membership.team_id IN (SELECT id FROM scope) AND person.kind = 'person'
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
/// Nichtmitglied keine Sperre hält und nicht an einer fremden Umbenennung wartet.
pub async fn lock_member_team(
    connection: &mut PgConnection,
    person: PersonId,
    team: TeamId,
) -> Result<Option<String>, sqlx::Error> {
    if !is_member(&mut *connection, person, team).await? {
        return Ok(None);
    }
    sqlx::query_scalar!(
        "SELECT name FROM team WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
        team.uuid()
    )
    .fetch_optional(connection)
    .await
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
        r#"WITH RECURSIVE reachable (id) AS (
               SELECT team.id
               FROM membership
               JOIN team ON team.id = membership.team_id
               WHERE membership.person_id = $1 AND team.deleted_at IS NULL
             UNION
               SELECT parent.id
               FROM reachable
               JOIN team child ON child.id = reachable.id
               JOIN team parent ON parent.id = child.parent_team_id
               WHERE parent.deleted_at IS NULL
                 AND EXISTS (SELECT 1 FROM person WHERE person.id = $1 AND person.kind = 'person')
           )
           SELECT team.id, team.name, team.parent_team_id
           FROM reachable
           JOIN team ON team.id = reachable.id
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
