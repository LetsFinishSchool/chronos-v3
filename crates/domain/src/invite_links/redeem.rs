//! Operationen `team_link.preview` und `team_link.redeem`: Beitritt zu einem Wurzel-Team über einen
//! Team-Link, mit Konto. Der Beitritt als Gast ohne Konto folgt in einem eigenen Task.

use chronos_core::invite_token::InviteToken;
use chronos_core::schema::JsonSchema;
use chronos_core::{
    ActorKind, Change, Context, Error, ErrorCode, Event, Mode, Operation, Scope, register_operation,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::PgConnection;

use chronos_core::PersonId;
use chronos_core::invite_links::{InviteLink, InviteLinkId, InviteLinkTarget};

use super::find_valid;
use crate::teams::{TeamId, add_member, is_member};

/// Der Team-Link zum Token samt Team, oder `None`. Termin-Links, unbekannte, widerrufene und
/// abgelaufene Token sind für den Aufrufer nicht zu unterscheiden.
async fn find_team_link(
    connection: &mut PgConnection,
    token: &str,
) -> Result<Option<(InviteLink, TeamId)>, sqlx::Error> {
    let found = find_valid(connection, &InviteToken::from_fragment(token)).await?;
    Ok(found.and_then(|link| match link.target {
        InviteLinkTarget::Team(team) => Some((link, TeamId::new(team))),
        InviteLinkTarget::Appointment(_) => None,
    }))
}

/// Nimmt die Person über einen Team-Link in ein Wurzel-Team auf und schreibt dafür Verlauf und
/// Ereignis; `false`, wenn sie dort schon Mitglied ist. Ein Unter-Team lehnt es mit
/// `validation_error` am Feld `field` und dem Grund `guests_only` ab.
pub(super) async fn join_root_team(
    ctx: &mut Context<'_>,
    link_id: InviteLinkId,
    team: TeamId,
    person: PersonId,
    field: &'static str,
) -> Result<bool, Error> {
    // Geteilte Sperre wie in `team.create`: Ein gleichzeitiges `team.delete` wartet, und
    // danach sieht diese Abfrage `deleted_at`, sodass niemand in ein gelöschtes Team eintritt.
    let sub_team = sqlx::query_scalar!(
        r#"SELECT parent_team_id IS NOT NULL AS "sub_team!"
           FROM team WHERE id = $1 AND deleted_at IS NULL FOR SHARE"#,
        team.uuid()
    )
    .fetch_optional(ctx.db())
    .await?
    .ok_or_else(Error::not_found)?;
    if sub_team {
        return Err(Error::new(ErrorCode::ValidationError)
            .with("field", field)
            .with("reason", "guests_only"));
    }
    if is_member(ctx.db(), person, team).await? {
        return Ok(false);
    }
    // Zwei gleichzeitige Einlösungen der Person sehen beide „kein Mitglied“; nur die, deren
    // Einfügen wirklich eine Zeile anlegt, schreibt Verlauf und Ereignis.
    if !add_member(ctx.db(), team, person).await? {
        return Ok(false);
    }
    ctx.record_change(Change {
        bundle_id: None,
        action: "team.member_add".to_owned(),
        object_kind: "team".to_owned(),
        object_id: team.uuid(),
        previous_state: None,
        new_state: Some(json!({ "person_id": person, "via": "link", "link_id": link_id })),
    })?;
    ctx.emit(Event {
        name: "team.member_added".to_owned(),
        payload: json!({
            "team_id": team,
            "person_id": person,
            "via": "link",
            "link_id": link_id,
        }),
    })?;
    Ok(true)
}

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct PreviewTeamLink {
    /// The token from the link's fragment.
    pub token: String,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct TeamLinkPreview {
    pub team_name: String,
    /// `true` if the team is a sub-team: joining with an account is refused, only guests may
    /// join.
    pub guests_only: bool,
}

pub struct TeamLinkPreviewOperation;

impl Operation for TeamLinkPreviewOperation {
    type Params = PreviewTeamLink;
    type Output = TeamLinkPreview;
    const NAME: &'static str = "team_link.preview";
    const DESCRIPTION: &'static str = "Shows the team behind a team link before sign-in: its name and whether only guests may join (sub-team). Unknown, revoked and expired tokens, appointment links and deleted teams all get the same `not_found`.";
    const MODE: Mode = Mode::Read;

    fn scope(_: &PreviewTeamLink) -> Scope {
        Scope::Public
    }

    async fn run(ctx: &mut Context<'_>, params: PreviewTeamLink) -> Result<TeamLinkPreview, Error> {
        let (_, team) = find_team_link(ctx.db(), &params.token)
            .await?
            .ok_or_else(Error::not_found)?;
        let row = sqlx::query!(
            r#"SELECT name, parent_team_id IS NOT NULL AS "sub_team!"
               FROM team WHERE id = $1 AND deleted_at IS NULL"#,
            team.uuid()
        )
        .fetch_optional(ctx.db())
        .await?
        .ok_or_else(Error::not_found)?;
        Ok(TeamLinkPreview {
            team_name: row.name,
            guests_only: row.sub_team,
        })
    }
}
register_operation!(TeamLinkPreviewOperation);

#[derive(Deserialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct RedeemTeamLink {
    /// The token from the link's fragment.
    pub token: String,
}

#[derive(Serialize, JsonSchema)]
#[schemars(crate = "chronos_core::schema::schemars")]
pub struct TeamLinkRedeemed {
    pub team_id: TeamId,
    /// `false` if the person already has a membership in this team itself.
    pub joined: bool,
}

pub struct TeamLinkRedeem;

impl Operation for TeamLinkRedeem {
    type Params = RedeemTeamLink;
    type Output = TeamLinkRedeemed;
    const NAME: &'static str = "team_link.redeem";
    const DESCRIPTION: &'static str = "Joins the calling person to the root team behind a team link; joining again changes nothing (`joined` is `false`). A link of a sub-team is refused with `validation_error` on `token` with reason `guests_only`. Unknown, revoked and expired tokens, appointment links, deleted teams and guest callers all get the same `not_found`.";
    const MODE: Mode = Mode::Write;

    fn scope(_: &RedeemTeamLink) -> Scope {
        Scope::Authenticated
    }

    async fn run(ctx: &mut Context<'_>, params: RedeemTeamLink) -> Result<TeamLinkRedeemed, Error> {
        let principal = ctx.principal();
        if principal.kind() != ActorKind::Person {
            return Err(Error::not_found());
        }
        let person = principal.id();
        let (link, team) = find_team_link(ctx.db(), &params.token)
            .await?
            .ok_or_else(Error::not_found)?;
        let joined = join_root_team(ctx, link.id, team, person, "token").await?;
        Ok(TeamLinkRedeemed {
            team_id: team,
            joined,
        })
    }
}
register_operation!(TeamLinkRedeem);
