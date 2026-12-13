import { describe, expect, it, vi } from "vitest";
import { createTeam, deleteTeam, listTeams, previewTeamDeletion, renameTeam } from "#lib/teams/api";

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
    expect(await createTeam("  Technik ", { fetch })).toEqual({ kind: "created", team });
    expect(JSON.parse(fetch.mock.calls[0]![1].body)).toEqual({ name: "Technik" });
  });

  it.each([
    ["empty", "required"],
    ["too_long", "too-long"],
  ])("bildet validation_error/%s auf den Feldfehler %s ab", async (reason, error) => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "validation_error", params: { field: "name", reason } }, 422));
    expect(await createTeam("x", { fetch })).toEqual({ kind: "invalid-name", error });
  });

  it.each([
    ["Serverfehler", () => reply({ code: "internal", params: {} }, 500)],
    ["unbekannter Grund", () => reply({ code: "validation_error", params: { field: "name", reason: "neu" } }, 422)],
    ["Grund aus dem Prototyp", () => reply({ code: "validation_error", params: { field: "name", reason: "constructor" } }, 422)],
    ["anderes Feld", () => reply({ code: "validation_error", params: { field: "id", reason: "empty" } }, 422)],
    ["HTML statt JSON", () => new Response("<html>", { status: 502 })],
  ])("meldet bei %s einen allgemeinen Fehler", async (_name, response) => {
    const fetch = vi.fn().mockResolvedValue(response());
    expect(await createTeam("x", { fetch })).toEqual({ kind: "failed" });
  });

  it("meldet bei einem Netzfehler einen allgemeinen Fehler", async () => {
    const fetch = vi.fn().mockRejectedValue(new TypeError("offline"));
    expect(await createTeam("x", { fetch })).toEqual({ kind: "failed" });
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
  it("fragt team.delete_preview mit der Kennung und liefert Team und Zahl der Unter-Teams", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ ...team, sub_teams: 3 }));
    expect(await previewTeamDeletion(team.id, { fetch })).toEqual({ kind: "previewed", preview: { team, subTeams: 3 } });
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
