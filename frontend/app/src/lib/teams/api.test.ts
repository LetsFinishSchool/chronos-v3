import { describe, expect, it, vi } from "vitest";
import { addMember, createTeam, deleteTeam, leaveTeam, listCandidates, listMembers, listTeams, previewTeamDeletion, removeMember, renameTeam } from "#lib/teams/api";

function reply(body: unknown, status = 200): Response {
  return new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } });
}

const team = { id: "0190a1b2-0000-7000-8000-000000000042", name: "Technik" };

describe("listTeams", () => {
  it("liefert die Teams aus team.list", async () => {
    const entry = { ...team, parent_team_id: null, member: true };
    const fetch = vi.fn().mockResolvedValue(reply({ teams: [entry] }));
    expect(await listTeams({ fetch })).toEqual([entry]);
    expect(fetch.mock.calls[0]![0]).toBe("/api/v1/operations/team.list");
  });

  it("behält Unter-Teams ohne Mitgliedschaft", async () => {
    const parent = { ...team, parent_team_id: null, member: true };
    const child = { id: "0190a1b2-0000-7000-8000-000000000043", name: "Licht", parent_team_id: team.id, member: false };
    const fetch = vi.fn().mockResolvedValue(reply({ teams: [parent, child] }));
    expect(await listTeams({ fetch })).toEqual([parent, child]);
  });

  it("wirft den ApiError bei einem Serverfehler", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "internal", params: {} }, 500));
    await expect(listTeams({ fetch })).rejects.toMatchObject({ code: "internal", status: 500 });
  });
});

describe("createTeam", () => {
  it("sendet den getrimmten Namen und liefert das Team", async () => {
    const fetch = vi.fn().mockResolvedValue(reply(team));
    expect(await createTeam("  Technik ", undefined, { fetch })).toEqual({ kind: "created", team });
    expect(JSON.parse(fetch.mock.calls[0]![1].body)).toEqual({ name: "Technik" });
  });

  it.each([
    ["empty", "required"],
    ["too_long", "too-long"],
  ])("bildet validation_error/%s auf den Feldfehler %s ab", async (reason, error) => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "validation_error", params: { field: "name", reason } }, 422));
    expect(await createTeam("x", undefined, { fetch })).toEqual({ kind: "invalid-name", error });
  });

  it.each([
    ["Serverfehler", () => reply({ code: "internal", params: {} }, 500)],
    ["unbekannter Grund", () => reply({ code: "validation_error", params: { field: "name", reason: "neu" } }, 422)],
    ["Grund aus dem Prototyp", () => reply({ code: "validation_error", params: { field: "name", reason: "constructor" } }, 422)],
    ["anderes Feld", () => reply({ code: "validation_error", params: { field: "id", reason: "empty" } }, 422)],
    ["HTML statt JSON", () => new Response("<html>", { status: 502 })],
  ])("meldet bei %s einen allgemeinen Fehler", async (_name, response) => {
    const fetch = vi.fn().mockResolvedValue(response());
    expect(await createTeam("x", undefined, { fetch })).toEqual({ kind: "failed" });
  });

  it("meldet bei einem Netzfehler einen allgemeinen Fehler", async () => {
    const fetch = vi.fn().mockRejectedValue(new TypeError("offline"));
    expect(await createTeam("x", undefined, { fetch })).toEqual({ kind: "failed" });
  });
});

describe("createTeam als Unter-Team", () => {
  const parentId = "0190a1b2-0000-7000-8000-000000000001";

  it("sendet parent_team_id und liefert das Team", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ ...team, parent_team_id: parentId }));
    expect(await createTeam("  Technik ", parentId, { fetch })).toMatchObject({ kind: "created", team: { id: team.id, name: team.name } });
    expect(JSON.parse(fetch.mock.calls[0]![1].body)).toEqual({ name: "Technik", parent_team_id: parentId });
  });

  it("sendet ohne Oberteam kein parent_team_id", async () => {
    const fetch = vi.fn().mockResolvedValue(reply(team));
    await createTeam("Technik", undefined, { fetch });
    expect(JSON.parse(fetch.mock.calls[0]![1].body)).toEqual({ name: "Technik" });
  });

  it("meldet not_found (Team verschwunden oder Mitgliedschaft weg) als fehlende Berechtigung", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "not_found", params: {} }, 404));
    expect(await createTeam("x", parentId, { fetch })).toEqual({ kind: "not-permitted" });
  });

  it("behandelt not_found ohne Oberteam als allgemeinen Fehler", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "not_found", params: {} }, 404));
    expect(await createTeam("x", undefined, { fetch })).toEqual({ kind: "failed" });
  });

  it.each([
    ["empty", "required"],
    ["too_long", "too-long"],
  ])("bildet validation_error/%s auf den Feldfehler %s ab", async (reason, error) => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "validation_error", params: { field: "name", reason } }, 422));
    expect(await createTeam("x", parentId, { fetch })).toEqual({ kind: "invalid-name", error });
  });

  it("meldet einen Serverfehler als allgemeinen Fehler", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "internal", params: {} }, 500));
    expect(await createTeam("x", parentId, { fetch })).toEqual({ kind: "failed" });
  });
});

describe("renameTeam", () => {
  it("sendet Kennung und getrimmten Namen und liefert das Team", async () => {
    const renamed = { id: team.id, name: "Neu" };
    const fetch = vi.fn().mockResolvedValue(reply(renamed));
    expect(await renameTeam(team.id, "  Neu ", { fetch })).toEqual({ kind: "renamed", team: renamed });
    expect(fetch.mock.calls[0]![0]).toBe("/api/v1/operations/team.rename");
    expect(JSON.parse(fetch.mock.calls[0]![1].body)).toEqual({ team_id: team.id, name: "Neu" });
  });

  it.each([
    ["empty", "required"],
    ["too_long", "too-long"],
  ])("bildet validation_error/%s auf den Feldfehler %s ab", async (reason, error) => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "validation_error", params: { field: "name", reason } }, 422));
    expect(await renameTeam(team.id, "x", { fetch })).toEqual({ kind: "invalid-name", error });
  });

  it("meldet not_found (Nichtmitglied oder unbekanntes Team) als fehlende Berechtigung", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "not_found", params: {} }, 404));
    expect(await renameTeam(team.id, "x", { fetch })).toEqual({ kind: "not-permitted" });
  });

  it.each([
    ["Serverfehler", () => reply({ code: "internal", params: {} }, 500)],
    ["unbekannter Grund", () => reply({ code: "validation_error", params: { field: "name", reason: "neu" } }, 422)],
    ["anderes Feld", () => reply({ code: "validation_error", params: { field: "team_id", reason: "empty" } }, 422)],
    ["HTML statt JSON", () => new Response("<html>", { status: 502 })],
  ])("meldet bei %s einen allgemeinen Fehler", async (_name, response) => {
    const fetch = vi.fn().mockResolvedValue(response());
    expect(await renameTeam(team.id, "x", { fetch })).toEqual({ kind: "failed" });
  });

  it("meldet bei einem Netzfehler einen allgemeinen Fehler", async () => {
    const fetch = vi.fn().mockRejectedValue(new TypeError("offline"));
    expect(await renameTeam(team.id, "x", { fetch })).toEqual({ kind: "failed" });
  });
});

describe("previewTeamDeletion", () => {
  it("fragt team.delete_preview mit der Kennung und liefert Team, Zahl der Unter-Teams und der Termine", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ ...team, sub_teams: 3, appointments: 5 }));
    expect(await previewTeamDeletion(team.id, { fetch })).toEqual({ kind: "previewed", preview: { team, subTeams: 3, appointments: 5 } });
    expect(fetch.mock.calls[0]![0]).toBe("/api/v1/operations/team.delete_preview");
    expect(JSON.parse(fetch.mock.calls[0]![1].body)).toEqual({ team_id: team.id });
  });

  it("meldet not_found als fehlende Berechtigung", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "not_found", params: {} }, 404));
    expect(await previewTeamDeletion(team.id, { fetch })).toEqual({ kind: "not-permitted" });
  });

  it.each([
    ["Serverfehler", () => reply({ code: "internal", params: {} }, 500)],
    ["nicht angemeldet", () => reply({ code: "unauthenticated", params: {} }, 401)],
    ["HTML statt JSON", () => new Response("<html>", { status: 502 })],
  ])("meldet bei %s einen allgemeinen Fehler", async (_name, response) => {
    const fetch = vi.fn().mockResolvedValue(response());
    expect(await previewTeamDeletion(team.id, { fetch })).toEqual({ kind: "failed" });
  });

  it("meldet bei einem Netzfehler einen allgemeinen Fehler", async () => {
    const fetch = vi.fn().mockRejectedValue(new TypeError("offline"));
    expect(await previewTeamDeletion(team.id, { fetch })).toEqual({ kind: "failed" });
  });
});

describe("deleteTeam", () => {
  it("ruft team.delete mit der Kennung und liefert die Zahl der gelöschten Teams", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ id: team.id, deleted_teams: 4 }));
    expect(await deleteTeam(team.id, { fetch })).toEqual({ kind: "deleted", deletedTeams: 4 });
    expect(fetch.mock.calls[0]![0]).toBe("/api/v1/operations/team.delete");
    expect(JSON.parse(fetch.mock.calls[0]![1].body)).toEqual({ team_id: team.id });
  });

  it("meldet not_found (Nichtmitglied, unbekannt oder schon gelöscht) als fehlende Berechtigung", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "not_found", params: {} }, 404));
    expect(await deleteTeam(team.id, { fetch })).toEqual({ kind: "not-permitted" });
  });

  it.each([
    ["Serverfehler", () => reply({ code: "internal", params: {} }, 500)],
    ["HTML statt JSON", () => new Response("<html>", { status: 502 })],
  ])("meldet bei %s einen allgemeinen Fehler", async (_name, response) => {
    const fetch = vi.fn().mockResolvedValue(response());
    expect(await deleteTeam(team.id, { fetch })).toEqual({ kind: "failed" });
  });

  it("meldet bei einem Netzfehler einen allgemeinen Fehler", async () => {
    const fetch = vi.fn().mockRejectedValue(new TypeError("offline"));
    expect(await deleteTeam(team.id, { fetch })).toEqual({ kind: "failed" });
  });
});

const person = "0190a1b2-0000-7000-8000-0000000000aa";

describe("listMembers", () => {
  it("sendet die Team-Kennung und übersetzt die Einträge", async () => {
    const fetch = vi.fn().mockResolvedValue(
      reply({
        members: [
          { person_id: person, name: "Anna Albrecht", guest: false, self: true },
          { person_id: "p2", name: null, guest: true, self: false },
        ],
        truncated: true,
      }),
    );
    expect(await listMembers(team.id, { fetch })).toEqual({
      kind: "loaded",
      members: [
        { personId: person, name: "Anna Albrecht", guest: false, self: true },
        { personId: "p2", name: null, guest: true, self: false },
      ],
      truncated: true,
    });
    expect(fetch.mock.calls[0]![0]).toBe("/api/v1/operations/team.members");
    expect(JSON.parse(fetch.mock.calls[0]![1].body)).toEqual({ team_id: team.id });
  });

  it("meldet not_found als fehlende Berechtigung", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "not_found", params: {} }, 404));
    expect(await listMembers(team.id, { fetch })).toEqual({ kind: "not-permitted" });
  });

  it("meldet andere Fehler als Fehlschlag", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "internal", params: {} }, 500));
    expect(await listMembers(team.id, { fetch })).toEqual({ kind: "failed" });
  });
});

describe("removeMember", () => {
  it("entfernt die Person aus dem Team", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ team_id: team.id, person_id: person }));
    expect(await removeMember(team.id, person, { fetch })).toEqual({ kind: "removed" });
    expect(JSON.parse(fetch.mock.calls[0]![1].body)).toEqual({ team_id: team.id, person_id: person });
  });

  it.each([
    ["not_found", { code: "not_found", params: {} }, 404, "gone"],
    ["not_direct", { code: "validation_error", params: { field: "person", reason: "not_direct" } }, 422, "gone"],
    ["last_member", { code: "validation_error", params: { field: "person", reason: "last_member" } }, 422, "last-member"],
    ["anderer Grund", { code: "validation_error", params: { field: "person", reason: "neu" } }, 422, "failed"],
    ["anderes Feld", { code: "validation_error", params: { field: "team", reason: "last_member" } }, 422, "failed"],
    ["Serverfehler", { code: "internal", params: {} }, 500, "failed"],
  ])("bildet %s ab", async (_name, body, status, kind) => {
    const fetch = vi.fn().mockResolvedValue(reply(body, status));
    expect(await removeMember(team.id, person, { fetch })).toEqual({ kind });
  });
});

describe("leaveTeam", () => {
  it("verlässt das Team", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ team_id: team.id }));
    expect(await leaveTeam(team.id, { fetch })).toEqual({ kind: "left" });
    expect(JSON.parse(fetch.mock.calls[0]![1].body)).toEqual({ team_id: team.id });
  });

  it.each([
    ["not_found", { code: "not_found", params: {} }, 404, "not-permitted"],
    ["last_member", { code: "validation_error", params: { field: "person", reason: "last_member" } }, 422, "last-member"],
    ["Serverfehler", { code: "internal", params: {} }, 500, "failed"],
  ])("bildet %s ab", async (_name, body, status, kind) => {
    const fetch = vi.fn().mockResolvedValue(reply(body, status));
    expect(await leaveTeam(team.id, { fetch })).toEqual({ kind });
  });
});

describe("listCandidates", () => {
  const person = "0190a1b2-1111-7000-8000-000000000001";

  it("ruft team.add_candidates ohne query bei leerer Suche", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ candidates: [{ person_id: person, name: "Ben Arnold" }, { person_id: "x", name: null }], truncated: true }));
    expect(await listCandidates(team.id, "  ", { fetch })).toEqual({
      kind: "loaded",
      candidates: [{ personId: person, name: "Ben Arnold" }, { personId: "x", name: null }],
      truncated: true,
    });
    expect(fetch.mock.calls[0]![0]).toBe("/api/v1/operations/team.add_candidates");
    expect(JSON.parse(fetch.mock.calls[0]![1].body)).toEqual({ team_id: team.id });
  });

  it("schickt die Suche ohne Leerraum am Rand", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ candidates: [], truncated: false }));
    await listCandidates(team.id, " ben ", { fetch });
    expect(JSON.parse(fetch.mock.calls[0]![1].body)).toEqual({ team_id: team.id, query: "ben" });
  });

  it.each([
    [404, { code: "not_found", params: {} }, "not-permitted"],
    [500, { code: "internal", params: {} }, "failed"],
    [422, { code: "validation_error", params: { field: "team_id", reason: "no_parent" } }, "failed"],
  ])("bildet Status %i auf %s ab", async (status, body, kind) => {
    const fetch = vi.fn().mockResolvedValue(reply(body, status));
    expect(await listCandidates(team.id, "", { fetch })).toEqual({ kind });
  });
});

describe("addMember", () => {
  const person = "0190a1b2-1111-7000-8000-000000000001";

  it("meldet added bei neuer Zeile und already bei vorhandener", async () => {
    const added = vi.fn().mockResolvedValue(reply({ team_id: team.id, person_id: person, added: true }));
    expect(await addMember(team.id, person, { fetch: added })).toEqual({ kind: "added" });
    expect(added.mock.calls[0]![0]).toBe("/api/v1/operations/team.add_member");
    expect(JSON.parse(added.mock.calls[0]![1].body)).toEqual({ team_id: team.id, person_id: person });
    const already = vi.fn().mockResolvedValue(reply({ team_id: team.id, person_id: person, added: false }));
    expect(await addMember(team.id, person, { fetch: already })).toEqual({ kind: "already" });
  });

  it.each([
    [404, { code: "not_found", params: {} }, "not-permitted"],
    [422, { code: "validation_error", params: { field: "person", reason: "not_in_parent" } }, "failed"],
    [500, { code: "internal", params: {} }, "failed"],
  ])("bildet Status %i auf %s ab", async (status, body, kind) => {
    const fetch = vi.fn().mockResolvedValue(reply(body, status));
    expect(await addMember(team.id, person, { fetch })).toEqual({ kind });
  });
});
