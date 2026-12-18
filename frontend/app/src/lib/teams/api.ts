import { ApiError, call } from "@chronos/api";
import type { CallOptions, TeamEntry } from "@chronos/api";
import type { NameError } from "#lib/teams/name";

// `create` und `rename` liefern nur Kennung und Name.
export type Team = Pick<TeamEntry, "id" | "name">;

export async function listTeams(options?: CallOptions): Promise<TeamEntry[]> {
  const { teams } = await call("team.list", {}, options);
  return teams;
}

export type CreateTeamResult =
  | { kind: "created"; team: Team }
  | { kind: "invalid-name"; error: NameError }
  | { kind: "not-permitted" }
  | { kind: "failed" };

const SERVER_REASONS = new Map<string, NameError>([
  ["empty", "required"],
  ["too_long", "too-long"],
]);

// Verschwindet das Oberteam oder endet die Mitgliedschaft, antwortet der Server mit `not_found` (#188).
export async function createTeam(name: string, parentId?: string, options?: CallOptions): Promise<CreateTeamResult> {
  try {
    const trimmed = name.trim();
    const team = await call("team.create", parentId ? { name: trimmed, parent_team_id: parentId } : { name: trimmed }, options);
    return { kind: "created", team };
  } catch (error) {
    if (error instanceof ApiError) {
      if (parentId && error.code === "not_found") return { kind: "not-permitted" };
      if (error.code === "validation_error" && error.params.field === "name") {
        const reason = SERVER_REASONS.get(error.params.reason ?? "");
        if (reason) return { kind: "invalid-name", error: reason };
      }
    }
    return { kind: "failed" };
  }
}

export type RenameTeamResult =
  | { kind: "renamed"; team: Team }
  | { kind: "invalid-name"; error: NameError }
  | { kind: "not-permitted" }
  | { kind: "failed" };

// Der Server antwortet Nichtmitgliedern und bei unbekanntem Team gleich mit `not_found` (#94).
export async function renameTeam(teamId: string, name: string, options?: CallOptions): Promise<RenameTeamResult> {
  try {
    const team = await call("team.rename", { team_id: teamId, name: name.trim() }, options);
    return { kind: "renamed", team };
  } catch (error) {
    if (error instanceof ApiError) {
      if (error.code === "not_found") return { kind: "not-permitted" };
      if (error.code === "validation_error" && error.params.field === "name") {
        const reason = SERVER_REASONS.get(error.params.reason ?? "");
        if (reason) return { kind: "invalid-name", error: reason };
      }
    }
    return { kind: "failed" };
  }
}

export type TeamDeletionPreview = { team: Team; subTeams: number; appointments: number };

export type PreviewTeamDeletionResult = { kind: "previewed"; preview: TeamDeletionPreview } | { kind: "not-permitted" } | { kind: "failed" };

// Wie bei `team.rename` antwortet der Server Nichtmitgliedern und bei unbekanntem oder gelöschtem Team gleich mit `not_found` (#194, #195).
export async function previewTeamDeletion(teamId: string, options?: CallOptions): Promise<PreviewTeamDeletionResult> {
  try {
    const { id, name, sub_teams, appointments } = await call("team.delete_preview", { team_id: teamId }, options);
    return { kind: "previewed", preview: { team: { id, name }, subTeams: sub_teams, appointments } };
  } catch (error) {
    if (error instanceof ApiError && error.code === "not_found") return { kind: "not-permitted" };
    return { kind: "failed" };
  }
}

export type DeleteTeamResult = { kind: "deleted"; deletedTeams: number } | { kind: "not-permitted" } | { kind: "failed" };

export async function deleteTeam(teamId: string, options?: CallOptions): Promise<DeleteTeamResult> {
  try {
    const { deleted_teams } = await call("team.delete", { team_id: teamId }, options);
    return { kind: "deleted", deletedTeams: deleted_teams };
  } catch (error) {
    if (error instanceof ApiError && error.code === "not_found") return { kind: "not-permitted" };
    return { kind: "failed" };
  }
}
