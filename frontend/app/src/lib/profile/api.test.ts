import { describe, expect, it, vi } from "vitest";
import { getProfile, updateProfile } from "./api";

function reply(body: unknown, status = 200): Response {
  return new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } });
}

function validation(params: Record<string, string>): Response {
  return reply({ code: "validation_error", params }, 400);
}

describe("getProfile", () => {
  it("übersetzt die Felder", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ display_name: null, language: "de" }));
    expect(await getProfile({ fetch })).toEqual({ displayName: null, language: "de" });
    expect(fetch.mock.calls[0]![0]).toBe("/api/v1/operations/person.get_profile");
  });

  it("wirft bei einem Serverfehler", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "internal", params: {} }, 500));
    await expect(getProfile({ fetch })).rejects.toMatchObject({ code: "internal" });
  });
});

describe("updateProfile", () => {
  it("sendet den getrimmten Namen und null für die Browsersprache", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ display_name: "Maria", language: null }));
    expect(await updateProfile("  Maria ", null, { fetch })).toEqual({ kind: "saved", profile: { displayName: "Maria", language: null } });
    expect(JSON.parse(fetch.mock.calls[0]![1].body)).toEqual({ display_name: "Maria", language: null });
  });

  it.each([
    ["empty", "required"],
    ["too_long", "too-long"],
  ])("bildet den Serverfehler %s ab", async (reason, error) => {
    const fetch = vi.fn().mockResolvedValue(validation({ field: "display_name", reason }));
    expect(await updateProfile("x", null, { fetch })).toEqual({ kind: "invalid-name", error });
  });

  it("meldet andere Fehler als gescheitert", async () => {
    expect((await updateProfile("x", "en", { fetch: vi.fn().mockResolvedValue(validation({ field: "language", reason: "invalid" })) })).kind).toBe("failed");
    expect((await updateProfile("x", "en", { fetch: vi.fn().mockRejectedValue(new TypeError("offline")) })).kind).toBe("failed");
    expect((await updateProfile("x", "en", { fetch: vi.fn().mockResolvedValue(reply({ code: "internal", params: {} }, 500)) })).kind).toBe("failed");
  });
});
