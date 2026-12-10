import { afterEach, describe, expect, it, vi } from "vitest";
import { ApiError, createCall, setUnauthenticatedHandler } from "../src/client.js";
import { getSession } from "../src/session.js";
import type { Operations } from "./fixtures/generated/operations.js";

function json(body: unknown, status = 200): Response {
  return new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } });
}

describe("getSession", () => {
  it("fragt GET /api/v1/session und liefert authenticated", async () => {
    const fetch = vi.fn().mockResolvedValue(json({ authenticated: true }));

    await expect(getSession({ fetch })).resolves.toEqual({ authenticated: true });

    const [url, init] = fetch.mock.calls[0]!;
    expect(url).toBe("/api/v1/session");
    expect(init.method).toBeUndefined();
  });

  it("liefert authenticated: false für eine abgemeldete Person", async () => {
    const fetch = vi.fn().mockResolvedValue(json({ authenticated: false }));
    await expect(getSession({ fetch })).resolves.toEqual({ authenticated: false });
  });

  it("setzt baseUrl vor den Pfad", async () => {
    const fetch = vi.fn().mockResolvedValue(json({ authenticated: false }));
    await getSession({ fetch, baseUrl: "https://example.test" });
    expect(fetch.mock.calls[0]![0]).toBe("https://example.test/api/v1/session");
  });

  it("bildet einen Fehlerkörper auf ApiError ab", async () => {
    const fetch = vi.fn().mockResolvedValue(json({ code: "internal", params: {}, correlation_id: "c1" }, 500));
    const error = await getSession({ fetch }).catch((e: unknown) => e);
    expect(error).toBeInstanceOf(ApiError);
    expect(error).toMatchObject({ code: "internal", status: 500, correlationId: "c1" });
  });

  it("meldet einen Netzfehler als network", async () => {
    const fetch = vi.fn().mockRejectedValue(new TypeError("offline"));
    await expect(getSession({ fetch })).rejects.toMatchObject({ code: "network" });
  });

  it.each([
    ["ohne authenticated", json({})],
    ["mit falschem Typ", json({ authenticated: "yes" })],
    ["kein JSON", new Response("<html>", { status: 200 })],
  ])("meldet einen Körper %s als invalid_response", async (_name, response) => {
    const fetch = vi.fn().mockResolvedValue(response);
    await expect(getSession({ fetch })).rejects.toMatchObject({ code: "invalid_response", status: 200 });
  });
});

describe("setUnauthenticatedHandler", () => {
  const call = createCall<Operations>();
  const owner = "0190a1b2-0000-7000-8000-000000000001";
  const unauthenticated = () => json({ code: "unauthenticated", params: {} }, 401);

  afterEach(() => setUnauthenticatedHandler(undefined));

  it("ruft den Handler bei unauthenticated auf und wirft den Fehler trotzdem", async () => {
    const handler = vi.fn();
    setUnauthenticatedHandler(handler);
    const fetch = vi.fn().mockResolvedValue(unauthenticated());

    await expect(call("notes.read", { id: "n1", owner }, { fetch })).rejects.toMatchObject({ code: "unauthenticated" });

    expect(handler).toHaveBeenCalledOnce();
    expect(handler.mock.calls[0]![0]).toMatchObject({ code: "unauthenticated", status: 401 });
  });

  it("ruft den Handler bei anderen Fehlern und bei Erfolg nicht auf", async () => {
    const handler = vi.fn();
    setUnauthenticatedHandler(handler);

    await call("notes.read", { id: "n1", owner }, { fetch: vi.fn().mockResolvedValue(json({ code: "not_found", params: {} }, 404)) }).catch(() => {});
    await call("notes.read", { id: "n1", owner }, { fetch: vi.fn().mockResolvedValue(json({ text: "x" })) });

    expect(handler).not.toHaveBeenCalled();
  });

  it("funktioniert ohne Handler und nach dem Entfernen", async () => {
    setUnauthenticatedHandler(vi.fn());
    setUnauthenticatedHandler(undefined);
    const fetch = vi.fn().mockResolvedValue(unauthenticated());
    await expect(call("notes.read", { id: "n1", owner }, { fetch })).rejects.toMatchObject({ code: "unauthenticated" });
  });
});
