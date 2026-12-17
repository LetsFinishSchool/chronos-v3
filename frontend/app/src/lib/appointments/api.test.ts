import { describe, expect, it, vi } from "vitest";
import { createAppointment, getAppointment, listAppointments } from "#lib/appointments/api";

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
