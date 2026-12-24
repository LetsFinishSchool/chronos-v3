import { describe, expect, it, vi } from "vitest";
import { ApiError } from "../src/client.js";
import { getInstance } from "../src/instance.js";

function json(body: unknown, status = 200): Response {
  return new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } });
}

describe("getInstance", () => {
  it("fragt GET /api/v1/instance und liefert staging", async () => {
    const fetch = vi.fn().mockResolvedValue(json({ label: "staging" }));
    await expect(getInstance({ fetch })).resolves.toEqual({ label: "staging", vapidPublicKey: null });
    expect(fetch.mock.calls[0]![0]).toBe("/api/v1/instance");
  });

  it("liefert null für Produktion", async () => {
    const fetch = vi.fn().mockResolvedValue(json({ label: null }));
    await expect(getInstance({ fetch })).resolves.toEqual({ label: null, vapidPublicKey: null });
  });

  it("setzt baseUrl vor den Pfad", async () => {
    const fetch = vi.fn().mockResolvedValue(json({ label: null }));
    await getInstance({ fetch, baseUrl: "https://example.test" });
    expect(fetch.mock.calls[0]![0]).toBe("https://example.test/api/v1/instance");
  });

  it("liefert den öffentlichen VAPID-Schlüssel, wenn der Server einen meldet", async () => {
    const fetch = vi.fn().mockResolvedValue(json({ label: null, vapidPublicKey: "BEl62iUY" }));
    await expect(getInstance({ fetch })).resolves.toEqual({ label: null, vapidPublicKey: "BEl62iUY" });
  });

  it("behandelt einen unbrauchbaren Schlüssel als nicht eingerichtet", async () => {
    for (const vapidPublicKey of ["", 7, {}]) {
      const fetch = vi.fn().mockResolvedValue(json({ label: "staging", vapidPublicKey }));
      await expect(getInstance({ fetch })).resolves.toEqual({ label: "staging", vapidPublicKey: null });
    }
  });

  it("lehnt einen unbekannten Namen als ungültige Antwort ab", async () => {
    const fetch = vi.fn().mockResolvedValue(json({ label: "production" }));
    await expect(getInstance({ fetch })).rejects.toMatchObject({ code: "invalid_response" });
  });

  it("lehnt unlesbaren Körper ab", async () => {
    const fetch = vi.fn().mockResolvedValue(new Response("<html>", { status: 200 }));
    await expect(getInstance({ fetch })).rejects.toBeInstanceOf(ApiError);
  });

  it("bildet einen Fehlerkörper auf ApiError ab", async () => {
    const fetch = vi.fn().mockResolvedValue(json({ code: "internal", params: {}, correlation_id: "c1" }, 500));
    await expect(getInstance({ fetch })).rejects.toMatchObject({ code: "internal", status: 500 });
  });

  it("meldet einen Netzfehler als network", async () => {
    const fetch = vi.fn().mockRejectedValue(new TypeError("offline"));
    await expect(getInstance({ fetch })).rejects.toMatchObject({ code: "network" });
  });
});
