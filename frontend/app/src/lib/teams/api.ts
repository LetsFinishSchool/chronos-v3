import { ApiError, call } from "@chronos/api";
import type { CallOptions, TeamEntry } from "@chronos/api";
import type { NameError } from "#lib/teams/name";

export type Team = TeamEntry;

/** Alle Zugriffe der Teamseiten auf den Server; die Oberfläche ruft nirgends `fetch` selbst auf. */
export async function listTeams(options?: CallOptions): Promise<Team[]> {
  const { teams } = await call("team.list", {}, options);
  return teams;
}

export type CreateTeamResult =
  | { kind: "created"; team: Team }
  /** Der Server hat den Namen abgelehnt (`validation_error` für das Feld `name`). */
  | { kind: "invalid-name"; error: NameError }
  | { kind: "failed" };

const SERVER_REASONS: Record<string, NameError> = { empty: "required", too_long: "too-long" };

export async function createTeam(name: string, options?: CallOptions): Promise<CreateTeamResult> {
  try {
    const team = await call("team.create", { name: name.trim() }, options);
    return { kind: "created", team };
  } catch (error) {
    if (error instanceof ApiError && error.code === "validation_error" && error.params.field === "name") {
      const reason = SERVER_REASONS[error.params.reason ?? ""];
      if (reason) return { kind: "invalid-name", error: reason };
    }
    return { kind: "failed" };
  }
}
