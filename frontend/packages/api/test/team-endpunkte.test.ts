import { describe, expect, it, vi } from "vitest";
import { ApiError, call } from "../src/index.js";

// Antworten im Format der Endpunkte aus #96 (`crates/chronos/tests/team_http.rs`) mit den echten,
// erzeugten Operationen `team.*`, nicht mit den Beispielen aus den Fixtures.
const teamId = "0190a1b2-0000-7000-8000-000000000042";
const correlationId = "0190a1b2-0000-7000-8000-0000000000c1";

function reply(body: unknown, status = 200): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: { "content-type": "application/json", "x-correlation-id": correlationId },
  });
}

describe("call gegen die Team-Endpunkte aus #96", () => {
  it("legt ein Team an: POST /api/v1/operations/team.create, Antwort 200 mit Ergebnis", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ id: teamId, name: "Klasse 7a" }));

    const team = await call("team.create", { name: "Klasse 7a" }, { fetch });

    expect(team).toEqual({ id: teamId, name: "Klasse 7a" });
    const [url, init] = fetch.mock.calls[0]!;
    expect(url).toBe("/api/v1/operations/team.create");
    expect(init.method).toBe("POST");
    expect(JSON.parse(init.body)).toEqual({ name: "Klasse 7a" });
  });

  it("sendet für Operationen ohne Parameter `{}` und nie einen eigenen Korrelationskopf", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ teams: [{ id: teamId, name: "Klasse 7a" }] }));

    const { teams } = await call("team.list", {}, { fetch });

    expect(teams).toEqual([{ id: teamId, name: "Klasse 7a" }]);
    const [, init] = fetch.mock.calls[0]!;
    expect(init.body).toBe("{}");
    expect(Object.keys(init.headers).map((name: string) => name.toLowerCase())).not.toContain("x-correlation-id");
  });

  it("meldet leeren Namen als validation_error (422) mit Feld und Grund", async () => {
    const fetch = vi.fn().mockResolvedValue(
      reply({ code: "validation_error", params: { field: "name", reason: "empty" }, correlation_id: correlationId }, 422),
    );

    const error = await call("team.create", { name: "   " }, { fetch }).catch((e: unknown) => e);

    expect(error).toBeInstanceOf(ApiError);
    expect(error).toMatchObject({
      code: "validation_error",
      status: 422,
      params: { field: "name", reason: "empty" },
      correlationId,
    });
  });

  it("meldet ein fremdes Team als not_found (404)", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "not_found", params: {}, correlation_id: correlationId }, 404));

    await expect(call("team.rename", { team_id: teamId, name: "Neu" }, { fetch })).rejects.toMatchObject({
      code: "not_found",
      status: 404,
      correlationId,
    });
  });

  it("meldet fehlende Anmeldung als unauthenticated (401)", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "unauthenticated", params: {}, correlation_id: correlationId }, 401));

    await expect(call("team.list", {}, { fetch })).rejects.toMatchObject({ code: "unauthenticated", status: 401 });
  });
});
