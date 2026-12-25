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

export type Member = { personId: string; name: string | null; guest: boolean; self: boolean };

export type ListMembersResult = { kind: "loaded"; members: Member[]; truncated: boolean } | { kind: "not-permitted" } | { kind: "failed" };

// Nichtmitglieder, Gäste, unbekannte und gelöschte Teams bekommen gleich `not_found` (#458).
export async function listMembers(teamId: string, options?: CallOptions): Promise<ListMembersResult> {
  try {
    const { members, truncated } = await call("team.members", { team_id: teamId }, options);
    return {
      kind: "loaded",
      members: members.map((member) => ({ personId: member.person_id, name: member.name, guest: member.guest, self: member.self })),
      truncated,
    };
  } catch (error) {
    if (error instanceof ApiError && error.code === "not_found") return { kind: "not-permitted" };
    return { kind: "failed" };
  }
}

function isLastMember(error: ApiError): boolean {
  return error.code === "validation_error" && error.params.field === "person" && error.params.reason === "last_member";
}

// `gone`: Das Team, die eigene Mitgliedschaft oder die der Person gibt es nicht mehr (`not_found`, Grund `not_direct`).
export type RemoveMemberResult = { kind: "removed" } | { kind: "gone" } | { kind: "last-member" } | { kind: "failed" };

export async function removeMember(teamId: string, personId: string, options?: CallOptions): Promise<RemoveMemberResult> {
  try {
    await call("team.remove_member", { team_id: teamId, person_id: personId }, options);
    return { kind: "removed" };
  } catch (error) {
    if (error instanceof ApiError) {
      if (error.code === "not_found") return { kind: "gone" };
      if (error.code === "validation_error" && error.params.field === "person" && error.params.reason === "not_direct") return { kind: "gone" };
      if (isLastMember(error)) return { kind: "last-member" };
    }
    return { kind: "failed" };
  }
}

export type LeaveTeamResult = { kind: "left" } | { kind: "last-member" } | { kind: "not-permitted" } | { kind: "failed" };

export async function leaveTeam(teamId: string, options?: CallOptions): Promise<LeaveTeamResult> {
  try {
    await call("team.leave", { team_id: teamId }, options);
    return { kind: "left" };
  } catch (error) {
    if (error instanceof ApiError) {
      if (error.code === "not_found") return { kind: "not-permitted" };
      if (isLastMember(error)) return { kind: "last-member" };
    }
    return { kind: "failed" };
  }
}

export type Candidate = { personId: string; name: string | null };

export type ListCandidatesResult = { kind: "loaded"; candidates: Candidate[]; truncated: boolean } | { kind: "not-permitted" } | { kind: "failed" };

// Nichtmitglieder, Gäste, unbekannte und gelöschte Teams bekommen gleich `not_found`; ein Wurzel-Team `no_parent` (#460).
export async function listCandidates(teamId: string, query: string, options?: CallOptions): Promise<ListCandidatesResult> {
  try {
    const trimmed = query.trim();
    const params = trimmed ? { team_id: teamId, query: trimmed } : { team_id: teamId };
    const { candidates, truncated } = await call("team.add_candidates", params, options);
    return { kind: "loaded", candidates: candidates.map((candidate) => ({ personId: candidate.person_id, name: candidate.name })), truncated };
  } catch (error) {
    if (error instanceof ApiError && error.code === "not_found") return { kind: "not-permitted" };
    return { kind: "failed" };
  }
}

// `already`: Die Person hat schon eine eigene Zeile im Team (`added: false`).
// `not-permitted`: Das Team gibt es nicht mehr oder die Mitgliedschaft der Person am Dialog endete (`not_found`).
export type AddMemberResult = { kind: "added" } | { kind: "already" } | { kind: "not-permitted" } | { kind: "failed" };

export async function addMember(teamId: string, personId: string, options?: CallOptions): Promise<AddMemberResult> {
  try {
    const { added } = await call("team.add_member", { team_id: teamId, person_id: personId }, options);
    return { kind: added ? "added" : "already" };
  } catch (error) {
    if (error instanceof ApiError && error.code === "not_found") return { kind: "not-permitted" };
    return { kind: "failed" };
  }
}
