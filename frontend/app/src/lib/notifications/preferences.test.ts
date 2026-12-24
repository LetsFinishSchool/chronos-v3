import { describe, expect, it, vi } from "vitest";
import { setLanguage } from "#lib/i18n";
import { kindText, listPreferences, noChannelOn, setPreference } from "#lib/notifications/preferences";

function reply(body: unknown, status = 200): Response {
  return new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } });
}

describe("listPreferences", () => {
  it("liest notification_preference.list", async () => {
    const events = [{ event: "appointment.created", push: true, email: false }];
    const fetch = vi.fn().mockResolvedValue(reply({ events }));
    expect(await listPreferences({ fetch })).toEqual(events);
    expect(fetch.mock.calls[0]![0]).toBe("/api/v1/operations/notification_preference.list");
  });

  it("wirft den Fehler des Servers", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "internal", params: {} }, 500));
    await expect(listPreferences({ fetch })).rejects.toMatchObject({ code: "internal" });
  });
});

describe("setPreference", () => {
  it("sendet Ereignis, Kanal und Wert", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ event: "appointment.created", channel: "email", enabled: false }));
    expect(await setPreference("appointment.created", "email", false, { fetch })).toEqual({ kind: "saved" });
    expect(fetch.mock.calls[0]![0]).toBe("/api/v1/operations/notification_preference.set");
    expect(JSON.parse(fetch.mock.calls[0]![1].body)).toEqual({ event: "appointment.created", channel: "email", enabled: false });
  });

  it.each([500, 422])("meldet Status %i als Fehlschlag", async (status) => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "validation_error", params: {} }, status));
    expect(await setPreference("appointment.created", "push", true, { fetch })).toEqual({ kind: "failed" });
  });

  it("meldet einen Netzfehler als Fehlschlag", async () => {
    const fetch = vi.fn().mockRejectedValue(new TypeError("offline"));
    expect(await setPreference("appointment.created", "push", true, { fetch })).toEqual({ kind: "failed" });
  });
});

describe("kindText und noChannelOn", () => {
  it("liest Beschriftung und Satz zur bekannten Ereignisart", () => {
    setLanguage("de");
    expect(kindText("appointment.created")).toEqual({ label: "Einladung zu einem Termin", hint: "Ein Termin wird angelegt und du bist eingeladen." });
  });

  it("zeigt bei unbekannter Ereignisart den Namen ohne Satz", () => {
    expect(kindText("message.posted")).toEqual({ label: "message.posted", hint: undefined });
  });

  it("erkennt beide Kanäle aus", () => {
    expect(noChannelOn({ event: "x", push: false, email: false })).toBe(true);
    expect(noChannelOn({ event: "x", push: false, email: true })).toBe(false);
  });
});
