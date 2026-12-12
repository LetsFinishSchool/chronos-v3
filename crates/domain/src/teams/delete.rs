//! Löschzustand für Teams (K-004, #33): markiert ein Team samt Unter-Teams als gelöscht. Eine
//! Operation `team.delete` und der Verlauf gehören nicht hierher (#195, #34).

use sqlx::PgConnection;
use uuid::Uuid;

use super::TeamId;

/// Ergebnis von [`delete_team_tree`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeletedTeams {
    /// Gemeinsame Kennung aller in diesem Aufruf gelöschten Teams. Ist `team_ids` leer, wurde
    /// nichts gelöscht und die Kennung ist ungenutzt.
    pub group_id: Uuid,
    /// Neu gelöschte Teams, das angegebene Team zuerst, danach Ebene für Ebene.
    pub team_ids: Vec<TeamId>,
}

/// Markiert das Team und alle lebenden Unter-Teams mit derselben Gruppenkennung und der Zeit
/// der Transaktion. Bereits gelöschte Teams, auch ein bereits gelöschter Unterast, bleiben
/// unverändert, ein erneuter Aufruf ändert daher nichts.
///
/// Die Unter-Teams werden ebenenweise markiert statt mit einer einzigen Rekursion: Ein
/// gleichzeitig angelegtes Unter-Team (`team.create` sperrt das Elternteam mit `FOR SHARE`,
/// #188) sieht die nächste Ebenenabfrage unter READ COMMITTED noch, eine einzige Rekursion mit
/// ihrem früheren Snapshot nicht.
pub async fn delete_team_tree(
    connection: &mut PgConnection,
    team: TeamId,
) -> Result<DeletedTeams, sqlx::Error> {
    let group_id: Uuid = sqlx::query_scalar!(r#"SELECT gen_random_uuid() AS "id!""#)
        .fetch_one(&mut *connection)
        .await?;

    let mut team_ids: Vec<TeamId> = sqlx::query_scalar!(
        "UPDATE team SET deleted_at = now(), deletion_group_id = $1 \
         WHERE id = $2 AND deleted_at IS NULL RETURNING id",
        group_id,
        team.uuid()
    )
    .fetch_all(&mut *connection)
    .await?
    .into_iter()
    .map(TeamId::new)
    .collect();
    if team_ids.is_empty() {
        return Ok(DeletedTeams { group_id, team_ids });
    }

    loop {
        let level = sqlx::query_scalar!(
            "UPDATE team SET deleted_at = now(), deletion_group_id = $1 \
             WHERE deleted_at IS NULL \
               AND parent_team_id IN (SELECT id FROM team WHERE deletion_group_id = $1) \
             RETURNING id",
            group_id
        )
        .fetch_all(&mut *connection)
        .await?;
        if level.is_empty() {
            return Ok(DeletedTeams { group_id, team_ids });
        }
        team_ids.extend(level.into_iter().map(TeamId::new));
    }
}
