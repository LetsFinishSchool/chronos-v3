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

  describe("Fehlerabbildung im Format von #96", () => {
    const correlationId = "0190a1b2-0000-7000-8000-0000000000c1";
    const cases = [
      {
        kategorie: "Validierung",
        status: 422,
        body: { code: "validation_error", params: { field: "name", reason: "empty" } },
      },
      { kategorie: "Parameter", status: 422, body: { code: "invalid_params", params: {} } },
      { kategorie: "Berechtigung (nicht angemeldet)", status: 401, body: { code: "unauthenticated", params: {} } },
      { kategorie: "Berechtigung (Test-Principal)", status: 403, body: { code: "test_principal_forbidden", params: {} } },
      { kategorie: "Berechtigung (falsche Herkunft)", status: 403, body: { code: "invalid_origin", params: {} } },
      { kategorie: "nicht gefunden", status: 404, body: { code: "not_found", params: {} } },
      // Der Server kennt heute keinen Konflikt-Code (409); ein späterer Code muss ohne Änderung am Client ankommen.
      { kategorie: "Konflikt", status: 409, body: { code: "conflict", params: { field: "name" } } },
      { kategorie: "Serverfehler", status: 500, body: { code: "internal", params: {} } },
    ];

    it.each(cases)("bildet $kategorie ($status) auf ApiError mit Code, Parametern und Korrelations-ID ab", async ({ status, body }) => {
      const fetch = vi.fn().mockResolvedValue(json({ ...body, correlation_id: correlationId }, status));

      const error = await call("notes.read", { id: "n1", owner }, { fetch }).catch((e: unknown) => e);

      expect(error).toBeInstanceOf(ApiError);
      expect(error).toMatchObject({ code: body.code, status, params: body.params, correlationId });
    });

    it("lässt params und correlationId weg, wenn der Körper sie nicht liefert", async () => {
      const fetch = vi.fn().mockResolvedValue(json({ code: "not_found" }, 404));
      const error = await call("notes.read", { id: "n1", owner }, { fetch }).catch((e: unknown) => e);
      expect(error).toMatchObject({ code: "not_found", status: 404, params: {} });
      expect((error as ApiError).correlationId).toBeUndefined();
    });

    it("übernimmt nur Textwerte als params", async () => {
      const fetch = vi.fn().mockResolvedValue(json({ code: "validation_error", params: { field: "name", n: 3 } }, 422));
      const error = await call("notes.read", { id: "n1", owner }, { fetch }).catch((e: unknown) => e);
      expect((error as ApiError).params).toEqual({ field: "name" });
    });

    it("meldet einen JSON-Körper ohne code als invalid_response", async () => {
      const fetch = vi.fn().mockResolvedValue(json({ message: "kaputt" }, 500));
      await expect(call("notes.read", { id: "n1", owner }, { fetch })).rejects.toMatchObject({
        code: "invalid_response",
        status: 500,
      });
    });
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
