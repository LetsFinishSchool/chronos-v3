import { ApiError, call } from "@chronos/api";
import type { CallOptions, TeamEntry } from "@chronos/api";
import type { NameError } from "#lib/teams/name";

// `create` und `rename` liefern nur Kennung und Name.
export type Team = Pick<TeamEntry, "id" | "name">;

export async function listTeams(options?: CallOptions): Promise<Team[]> {
  const { teams } = await call("team.list", {}, options);
  // Die flache Liste kann Unter-Teams ohne Mitgliedschaft weder umbenennen noch öffnen; den
  // Baum mit ihnen zeigt erst #190.
  return teams.filter((team) => team.member);
}

export type CreateTeamResult =
  | { kind: "created"; team: Team }
  | { kind: "invalid-name"; error: NameError }
  | { kind: "failed" };

const SERVER_REASONS = new Map<string, NameError>([
  ["empty", "required"],
  ["too_long", "too-long"],
]);

export async function createTeam(name: string, options?: CallOptions): Promise<CreateTeamResult> {
  try {
    const team = await call("team.create", { name: name.trim() }, options);
    return { kind: "created", team };
  } catch (error) {
    if (error instanceof ApiError && error.code === "validation_error" && error.params.field === "name") {
      const reason = SERVER_REASONS.get(error.params.reason ?? "");
      if (reason) return { kind: "invalid-name", error: reason };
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
