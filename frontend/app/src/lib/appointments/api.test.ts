import { describe, expect, it, vi } from "vitest";
import { cancelAppointment, createAppointment, deleteAppointment, getAppointment, getResponseSummary, listAppointments, reinstateAppointment, setResponse, updateAppointment } from "#lib/appointments/api";

function reply(body: unknown, status = 200): Response {
  return new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } });
}

const id = "0190a1b2-0000-7000-8000-000000000042";
const detail = {
  id,
  team_id: "0190a1b2-0000-7000-8000-000000000001",
  team_name: "Technik",
  title: "Leiterrunde",
  description: "",
  location: "",
  kind: "meeting",
  status: "planned",
  starts_at: "2026-12-14T18:00:00Z",
  ends_at: "2026-12-14T20:00:00Z",
  starts_local: "2026-12-14T19:00:00",
  ends_local: "2026-12-14T21:00:00",
  time_zone: "Europe/Berlin",
  my_response: null,
};

describe("listAppointments", () => {
  it("fragt kommende Termine mit past=false ab", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ appointments: [], truncated: false }));
    expect(await listAppointments(false, { fetch })).toEqual({ appointments: [], truncated: false });
    expect(fetch.mock.calls[0]![0]).toBe("/api/v1/operations/appointment.list");
    expect(JSON.parse(fetch.mock.calls[0]![1].body)).toEqual({ past: false });
  });

  it("fragt vergangene Termine mit past=true ab und meldet die Kürzung", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ appointments: [], truncated: true }));
    expect(await listAppointments(true, { fetch })).toEqual({ appointments: [], truncated: true });
    expect(JSON.parse(fetch.mock.calls[0]![1].body)).toEqual({ past: true });
  });

  it("wirft den ApiError bei einem Serverfehler", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "internal", params: {} }, 500));
    await expect(listAppointments(false, { fetch })).rejects.toMatchObject({ code: "internal", status: 500 });
  });
});

describe("getAppointment", () => {
  it("liefert den Termin", async () => {
    const fetch = vi.fn().mockResolvedValue(reply(detail));
    expect(await getAppointment(id, { fetch })).toEqual({ kind: "found", appointment: detail });
    expect(JSON.parse(fetch.mock.calls[0]![1].body)).toEqual({ id });
  });

  it("bildet not_found auf „nicht gefunden“ ab", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "not_found", params: {} }, 404));
    expect(await getAppointment(id, { fetch })).toEqual({ kind: "not-found" });
  });

  it("wirft jeden anderen Fehler weiter", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "internal", params: {} }, 500));
    await expect(getAppointment(id, { fetch })).rejects.toMatchObject({ code: "internal" });
  });
});

describe("createAppointment", () => {
  const ranged = {
    teamId: "0190a1b2-0000-7000-8000-000000000001",
    kind: "ranged" as const,
    title: "  Leiterrunde ",
    startsLocal: "2026-12-14T19:00",
    endsLocal: "2026-12-14T21:00",
    location: " Gemeindehaus ",
    description: "",
  };

  it("sendet „Mit Ende“ als meeting mit Ortszeiten und getrimmten Texten", async () => {
    const fetch = vi.fn().mockResolvedValue(reply(detail));
    expect(await createAppointment(ranged, { fetch })).toEqual({ kind: "created", appointment: detail });
    expect(fetch.mock.calls[0]![0]).toBe("/api/v1/operations/appointment.create");
    expect(JSON.parse(fetch.mock.calls[0]![1].body)).toEqual({
      team_id: ranged.teamId,
      kind: "meeting",
      title: "Leiterrunde",
      starts_local: "2026-12-14T19:00",
      ends_local: "2026-12-14T21:00",
      location: "Gemeindehaus",
      description: "",
    });
  });

  it("sendet „Nur Zeitpunkt“ als deadline ohne Ende, auch wenn eines gemerkt ist", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ ...detail, kind: "deadline" }));
    await createAppointment({ ...ranged, kind: "point" }, { fetch });
    const body = JSON.parse(fetch.mock.calls[0]![1].body);
    expect(body.kind).toBe("deadline");
    expect(body).not.toHaveProperty("ends_local");
  });

  it.each([
    ["title", "empty", "title", "empty"],
    ["title", "too_long", "title", "too-long"],
    ["location", "too_long", "location", "too-long"],
    ["description", "too_long", "description", "too-long"],
    ["starts_local", "invalid", "starts", "invalid"],
    ["ends_local", "not_after_start", "ends", "not-after-start"],
  ])("bildet validation_error für %s/%s auf das Formularfeld ab", async (serverField, serverReason, field, reason) => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "validation_error", params: { field: serverField, reason: serverReason } }, 422));
    expect(await createAppointment(ranged, { fetch })).toEqual({ kind: "invalid", field, reason });
  });

  it("bildet not_found auf „nicht berechtigt“ ab", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "not_found", params: {} }, 404));
    expect(await createAppointment(ranged, { fetch })).toEqual({ kind: "not-permitted" });
  });

  it("meldet unbekannte Felder und jeden anderen Fehler als fehlgeschlagen", async () => {
    const unknown = vi.fn().mockResolvedValue(reply({ code: "validation_error", params: { field: "kind", reason: "unknown" } }, 422));
    expect(await createAppointment(ranged, { fetch: unknown })).toEqual({ kind: "failed" });
    const broken = vi.fn().mockResolvedValue(reply({ code: "internal", params: {} }, 500));
    expect(await createAppointment(ranged, { fetch: broken })).toEqual({ kind: "failed" });
  });
});

describe("updateAppointment", () => {
  it("sendet nur die übergebenen Felder, Texte getrimmt", async () => {
    const fetch = vi.fn().mockResolvedValue(reply(detail));
    expect(await updateAppointment(id, { title: " Neu ", startsLocal: "2026-12-21T19:00" }, { fetch })).toEqual({ kind: "updated", appointment: detail });
    expect(fetch.mock.calls[0]![0]).toBe("/api/v1/operations/appointment.update");
    expect(JSON.parse(fetch.mock.calls[0]![1].body)).toEqual({ id, title: "Neu", starts_local: "2026-12-21T19:00" });
  });

  it("sendet einen geleerten Ort als leeren Text, damit der Server ihn löscht", async () => {
    const fetch = vi.fn().mockResolvedValue(reply(detail));
    await updateAppointment(id, { location: "  " }, { fetch });
    expect(JSON.parse(fetch.mock.calls[0]![1].body)).toEqual({ id, location: "" });
  });

  it("bildet validation_error auf das Formularfeld ab", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "validation_error", params: { field: "ends_local", reason: "not_after_start" } }, 422));
    expect(await updateAppointment(id, { endsLocal: "x" }, { fetch })).toEqual({ kind: "invalid", field: "ends", reason: "not-after-start" });
  });

  it("erkennt den inzwischen abgesagten Termin an field=status, reason=cancelled", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "validation_error", params: { field: "status", reason: "cancelled" } }, 422));
    expect(await updateAppointment(id, { title: "x" }, { fetch })).toEqual({ kind: "cancelled" });
  });

  it("bildet not_found auf „nicht mehr verfügbar“ ab", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "not_found", params: {} }, 404));
    expect(await updateAppointment(id, { title: "x" }, { fetch })).toEqual({ kind: "gone" });
  });

  it("meldet jeden anderen Fehler als failed", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "internal", params: {} }, 500));
    expect(await updateAppointment(id, { title: "x" }, { fetch })).toEqual({ kind: "failed" });
    expect(await updateAppointment(id, { title: "x" }, { fetch: vi.fn().mockRejectedValue(new TypeError("offline")) })).toEqual({ kind: "failed" });
  });
});

describe("cancelAppointment", () => {
  it("sagt den Termin ab und liefert ihn zurück", async () => {
    const cancelled = { ...detail, status: "cancelled" };
    const fetch = vi.fn().mockResolvedValue(reply(cancelled));
    expect(await cancelAppointment(id, { fetch })).toEqual({ kind: "cancelled", appointment: cancelled });
    expect(fetch.mock.calls[0]![0]).toBe("/api/v1/operations/appointment.cancel");
    expect(JSON.parse(fetch.mock.calls[0]![1].body)).toEqual({ id });
  });

  it("bildet not_found auf „nicht mehr verfügbar“ ab", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "not_found", params: {} }, 404));
    expect(await cancelAppointment(id, { fetch })).toEqual({ kind: "gone" });
  });

  it("meldet jeden anderen Fehler als failed", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "internal", params: {} }, 500));
    expect(await cancelAppointment(id, { fetch })).toEqual({ kind: "failed" });
  });
});

describe("reinstateAppointment", () => {
  it("nimmt die Absage zurück und liefert den Termin", async () => {
    const fetch = vi.fn().mockResolvedValue(reply(detail));
    expect(await reinstateAppointment(id, { fetch })).toEqual({ kind: "reinstated", appointment: detail });
    expect(fetch.mock.calls[0]![0]).toBe("/api/v1/operations/appointment.reinstate");
    expect(JSON.parse(fetch.mock.calls[0]![1].body)).toEqual({ id });
  });

  it("bildet not_found auf „nicht mehr verfügbar“ ab", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "not_found", params: {} }, 404));
    expect(await reinstateAppointment(id, { fetch })).toEqual({ kind: "gone" });
  });

  it("meldet jeden anderen Fehler als failed", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "internal", params: {} }, 500));
    expect(await reinstateAppointment(id, { fetch })).toEqual({ kind: "failed" });
    expect(await reinstateAppointment(id, { fetch: vi.fn().mockRejectedValue(new TypeError("offline")) })).toEqual({ kind: "failed" });
  });
});

describe("deleteAppointment", () => {
  it("löscht den Termin", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ id, title: "Leiterrunde" }));
    expect(await deleteAppointment(id, { fetch })).toEqual({ kind: "deleted" });
    expect(fetch.mock.calls[0]![0]).toBe("/api/v1/operations/appointment.delete");
    expect(JSON.parse(fetch.mock.calls[0]![1].body)).toEqual({ id });
  });

  it("bildet not_found auf „nicht mehr verfügbar“ ab", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "not_found", params: {} }, 404));
    expect(await deleteAppointment(id, { fetch })).toEqual({ kind: "gone" });
  });

  it("meldet jeden anderen Fehler als failed", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "internal", params: {} }, 500));
    expect(await deleteAppointment(id, { fetch })).toEqual({ kind: "failed" });
    expect(await deleteAppointment(id, { fetch: vi.fn().mockRejectedValue(new TypeError("offline")) })).toEqual({ kind: "failed" });
  });
});

describe("setResponse", () => {
  it("speichert die Antwort und liefert den Status des Servers", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ appointment_id: id, status: "accepted" }));
    expect(await setResponse(id, "accepted", { fetch })).toEqual({ kind: "saved", status: "accepted" });
    expect(fetch.mock.calls[0]![0]).toBe("/api/v1/operations/response.set");
    expect(JSON.parse(fetch.mock.calls[0]![1].body)).toEqual({ appointment_id: id, status: "accepted" });
  });

  it.each(["started", "cancelled"] as const)("bildet validation_error %s auf „closed“ ab", async (reason) => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "validation_error", params: { field: "appointment", reason } }, 422));
    expect(await setResponse(id, "declined", { fetch })).toEqual({ kind: "closed", reason });
  });

  it("bildet not_found auf „nicht mehr verfügbar“ ab", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "not_found", params: {} }, 404));
    expect(await setResponse(id, "accepted", { fetch })).toEqual({ kind: "gone" });
  });

  it("meldet no_response (Nur Zeitpunkt) als failed", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "validation_error", params: { field: "appointment", reason: "no_response" } }, 422));
    expect(await setResponse(id, "accepted", { fetch })).toEqual({ kind: "failed" });
  });

  it("meldet einen anderen Feldfehler, Serverfehler und Netzfehler als failed", async () => {
    const other = vi.fn().mockResolvedValue(reply({ code: "validation_error", params: { field: "status", reason: "unknown" } }, 422));
    expect(await setResponse(id, "accepted", { fetch: other })).toEqual({ kind: "failed" });
    const server = vi.fn().mockResolvedValue(reply({ code: "internal", params: {} }, 500));
    expect(await setResponse(id, "accepted", { fetch: server })).toEqual({ kind: "failed" });
    expect(await setResponse(id, "accepted", { fetch: vi.fn().mockRejectedValue(new TypeError("offline")) })).toEqual({ kind: "failed" });
  });
});

describe("getResponseSummary", () => {
  const summary = {
    responds: true,
    truncated: false,
    accepted: { count: 1, people: [{ id: "p1", display_name: "Emma" }] },
    declined: { count: 0, people: [] },
    open: { count: 0, people: [] },
  };

  it("liefert die Übersicht", async () => {
    const fetch = vi.fn().mockResolvedValue(reply(summary));
    expect(await getResponseSummary(id, { fetch })).toEqual({ kind: "found", summary });
    expect(fetch.mock.calls[0]![0]).toBe("/api/v1/operations/response.summary");
    expect(JSON.parse(fetch.mock.calls[0]![1].body)).toEqual({ appointment_id: id });
  });

  it("bildet not_found auf „nicht gefunden“ ab", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "not_found", params: {} }, 404));
    expect(await getResponseSummary(id, { fetch })).toEqual({ kind: "not-found" });
  });

  it("wirft jeden anderen Fehler weiter", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "internal", params: {} }, 500));
    await expect(getResponseSummary(id, { fetch })).rejects.toMatchObject({ code: "internal" });
  });
});
