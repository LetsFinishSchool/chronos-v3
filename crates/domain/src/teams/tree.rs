//! Abfragen im Team-Baum (K-001: oberhalb und unterhalb sind Kernoperationen). Der Baum ist
//! zyklenfrei, das stellt der Trigger `team_acyclic` sicher; die rekursiven Abfragen enden
//! deshalb von selbst. Gelöschte Teams (#33) erscheinen in keinem Ergebnis.

use sqlx::PgConnection;

use super::{TeamId, TeamNode};

/// Oberteams des Teams, das nächste zuerst, ohne das Team selbst und ohne gelöschte Oberteams.
/// Ein unbekanntes Team und eine Wurzel liefern eine leere Liste.
pub async fn ancestors_of(
    connection: &mut PgConnection,
    team: TeamId,
) -> Result<Vec<TeamId>, sqlx::Error> {
    let rows = sqlx::query_scalar!(
        r#"WITH RECURSIVE ancestor (id, depth) AS (
               SELECT parent.id, 1
               FROM team child
               JOIN team parent ON parent.id = child.parent_team_id
               WHERE child.id = $1
             UNION ALL
               SELECT parent.id, ancestor.depth + 1
               FROM ancestor
               JOIN team child ON child.id = ancestor.id
               JOIN team parent ON parent.id = child.parent_team_id
           )
           SELECT ancestor.id AS "id!"
           FROM ancestor
           JOIN team ON team.id = ancestor.id
           WHERE team.deleted_at IS NULL
           ORDER BY ancestor.depth"#,
        team.uuid()
    )
    .fetch_all(connection)
    .await?;
    Ok(rows.into_iter().map(TeamId::new).collect())
}

/// Teilbaum unterhalb des Teams ohne das Team selbst, in Tiefensuche (Eltern vor Kindern),
/// Geschwister nach Name, dann Kennung. Gelöschte Teams fehlen samt ihrem Teilbaum.
pub async fn descendants_of(
    connection: &mut PgConnection,
    team: TeamId,
) -> Result<Vec<TeamId>, sqlx::Error> {
    // Der Rang unter den Geschwistern steckt im Pfad, weil ORDER BY auf dem Pfad die
    // Tiefensuche ergibt: Ein Elternteil sortiert vor seinen Kindern, Äste bleiben beieinander.
    let rows = sqlx::query_scalar!(
        r#"WITH RECURSIVE ranked AS (
               SELECT id, parent_team_id,
                      row_number() OVER (PARTITION BY parent_team_id ORDER BY name, id) AS rank
               FROM team
               WHERE deleted_at IS NULL
           ),
           descendant (id, path) AS (
               SELECT id, ARRAY[rank]
               FROM ranked
               WHERE parent_team_id = $1
             UNION ALL
               SELECT ranked.id, descendant.path || ranked.rank
               FROM descendant
               JOIN ranked ON ranked.parent_team_id = descendant.id
           )
           SELECT id AS "id!" FROM descendant ORDER BY path"#,
        team.uuid()
    )
    .fetch_all(connection)
    .await?;
    Ok(rows.into_iter().map(TeamId::new).collect())
}

/// Der sichtbare Wald zu einer Menge von Teams: die Teams selbst und alle lebenden Unter-Teams
/// beliebiger Tiefe, flach in Tiefensuche (Wurzeln und Geschwister nach Name, dann Kennung).
/// Wurzel ist jedes Team, dessen Elternteil nicht in der Antwort steht; `parent_team_id` zeigt
/// deshalb nie aus der Antwort heraus. Gelöschte Teams fehlen samt ihrem Teilbaum, auch in
/// `members`. Eine Abfrage für alle Wurzeln, kein Aufruf je Team.
pub(super) async fn forest_of(
    connection: &mut PgConnection,
    members: &[TeamId],
) -> Result<Vec<TeamNode>, sqlx::Error> {
    let member_ids: Vec<_> = members.iter().map(|team| team.uuid()).collect();
    let rows = sqlx::query!(
        r#"WITH RECURSIVE visible (id) AS (
               SELECT id FROM team WHERE id = ANY($1) AND deleted_at IS NULL
             UNION
               SELECT child.id
               FROM visible
               JOIN team child ON child.parent_team_id = visible.id
               WHERE child.deleted_at IS NULL
           ),
           ranked AS (
               SELECT team.id, team.name, parent.id AS parent_id,
                      row_number() OVER (PARTITION BY parent.id ORDER BY team.name, team.id) AS rank
               FROM visible
               JOIN team ON team.id = visible.id
               LEFT JOIN visible parent ON parent.id = team.parent_team_id
           ),
           forest (id, path) AS (
               SELECT id, ARRAY[rank] FROM ranked WHERE parent_id IS NULL
             UNION ALL
               SELECT ranked.id, forest.path || ranked.rank
               FROM forest
               JOIN ranked ON ranked.parent_id = forest.id
           )
           SELECT ranked.id AS "id!", ranked.name AS "name!", ranked.parent_id AS "parent_team_id?",
                  ranked.id = ANY($1) AS "member!"
           FROM forest
           JOIN ranked ON ranked.id = forest.id
           ORDER BY forest.path"#,
        &member_ids
    )
    .fetch_all(connection)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| TeamNode {
            id: TeamId::new(row.id),
            name: row.name,
            parent_team_id: row.parent_team_id.map(TeamId::new),
            member: row.member,
        })
        .collect())
}
