import { describe, expect, expectTypeOf, it, vi } from "vitest";
import { ApiError, createCall } from "../src/client.js";
import type { Operations } from "./fixtures/generated/operations.js";

const call = createCall<Operations>();
const owner = "0190a1b2-0000-7000-8000-000000000001";

function json(body: unknown, status = 200): Response {
  return new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } });
}

describe("call", () => {
  it("sendet POST /api/v1/operations/<name> mit den Parametern als JSON und liefert das Ergebnis", async () => {
    const fetch = vi.fn().mockResolvedValue(json({ id: "n1" }));

    const result = await call("notes.create", { owner, text: "Hallo" }, { fetch });

    expect(result).toEqual({ id: "n1" });
    expect(fetch).toHaveBeenCalledOnce();
    const [url, init] = fetch.mock.calls[0]!;
    expect(url).toBe("/api/v1/operations/notes.create");
    expect(init.method).toBe("POST");
    expect(init.headers["content-type"]).toBe("application/json");
    expect(JSON.parse(init.body)).toEqual({ owner, text: "Hallo" });
  });

  it("setzt baseUrl vor den Pfad", async () => {
    const fetch = vi.fn().mockResolvedValue(json({ text: "x" }));
    await call("notes.read", { id: "n1", owner }, { fetch, baseUrl: "https://example.test" });
    expect(fetch.mock.calls[0]![0]).toBe("https://example.test/api/v1/operations/notes.read");
  });

  it("bildet eine Fehlerantwort auf ApiError mit Code und Status ab", async () => {
    const fetch = vi.fn().mockResolvedValue(json({ code: "forbidden" }, 403));
    const error = await call("notes.read", { id: "n1", owner }, { fetch }).catch((e: unknown) => e);
    expect(error).toBeInstanceOf(ApiError);
    expect(error).toMatchObject({ code: "forbidden", status: 403 });
  });

  it("meldet eine Fehlerantwort ohne lesbaren Code als invalid_response", async () => {
    const fetch = vi.fn().mockResolvedValue(new Response("<html>", { status: 502 }));
    await expect(call("notes.read", { id: "n1", owner }, { fetch })).rejects.toMatchObject({
      code: "invalid_response",
      status: 502,
    });
  });

  it("meldet einen Netzfehler als network", async () => {
    const fetch = vi.fn().mockRejectedValue(new TypeError("offline"));
    await expect(call("notes.read", { id: "n1", owner }, { fetch })).rejects.toMatchObject({
      code: "network",
    });
  });

  it("meldet eine erfolgreiche Antwort ohne JSON als invalid_response", async () => {
    const fetch = vi.fn().mockResolvedValue(new Response("nope", { status: 200 }));
    await expect(call("notes.read", { id: "n1", owner }, { fetch })).rejects.toMatchObject({
      code: "invalid_response",
    });
  });
});

// Typtests: `tsc --noEmit` (npm run typecheck) übersetzt diese Datei. Eine nicht benötigte
// `@ts-expect-error`-Zeile ist selbst ein Fehler, falsche Aufrufe müssen also scheitern.
describe("Typen von call", () => {
  it("leitet Parameter und Ergebnis aus dem Operationsnamen ab", () => {
    expectTypeOf(call<"notes.create">).returns.resolves.toEqualTypeOf<{ id: string }>();
    expectTypeOf(call<"notes.read">).parameter(1).toEqualTypeOf<{ id: string; owner: string }>();
  });

  it("lehnt falsche Parameter und unbekannte Operationen ab", () => {
    // Wird nur übersetzt, nicht ausgeführt.
    const compileOnly = (check: () => void) => check;
    compileOnly(() => {
      // @ts-expect-error: `text` fehlt
      call("notes.create", { owner });
      // @ts-expect-error: `text` hat den falschen Typ
      call("notes.create", { owner, text: 1 });
      // @ts-expect-error: unbekanntes Feld
      call("notes.create", { owner, text: "x", extra: true });
      // @ts-expect-error: Parameter einer anderen Operation
      call("notes.read", { owner, text: "x" });
      // @ts-expect-error: unbekannte Operation
      call("notes.unknown", {});
    });
  });
});
