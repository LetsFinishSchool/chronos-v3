import { describe, expect, it, vi } from "vitest";
import {
  addSubscription,
  clearEmail,
  findSubscription,
  getTargets,
  removeSubscription,
  resendConfirmation,
  setEmail,
  validateEmail,
} from "#lib/notifications/api";

function reply(body: unknown, status = 200): Response {
  return new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } });
}

function validation(field: string, reason: string) {
  return reply({ code: "validation_error", params: { field, reason } }, 422);
}

const wire = { email: "maria@example.org", email_confirmed: false, push_count: 2 };
const targets = { email: "maria@example.org", emailConfirmed: false, pushCount: 2 };

describe("getTargets", () => {
  it("liest person.notification_targets", async () => {
    const fetch = vi.fn().mockResolvedValue(reply(wire));
    expect(await getTargets({ fetch })).toEqual(targets);
    expect(fetch.mock.calls[0]![0]).toBe("/api/v1/operations/person.notification_targets");
  });

  it("wirft den Fehler des Servers", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "internal", params: {} }, 500));
    await expect(getTargets({ fetch })).rejects.toMatchObject({ code: "internal" });
  });
});

describe("validateEmail", () => {
  it.each([
    ["", "required"],
    ["   ", "required"],
    ["maria", "invalid"],
    ["maria@", "invalid"],
    ["@example.org", "invalid"],
    ["a@b@c", "invalid"],
    [`${"x".repeat(250)}@e.de`, "too-long"],
  ])("lehnt %j ab (%s)", (value, error) => {
    expect(validateEmail(value)).toBe(error);
  });

  it("lässt eine gewöhnliche Adresse zu, auch mit Leerzeichen am Rand", () => {
    expect(validateEmail("  maria@example.org ")).toBeUndefined();
  });
});

describe("setEmail", () => {
  it("sendet die getrimmte Adresse und liefert den Stand", async () => {
    const fetch = vi.fn().mockResolvedValue(reply(wire));
    expect(await setEmail("  maria@example.org ", { fetch })).toEqual({ kind: "saved", targets });
    expect(JSON.parse(fetch.mock.calls[0]![1].body)).toEqual({ email: "maria@example.org" });
  });

  it.each([
    ["empty", "required"],
    ["too_long", "too-long"],
    ["invalid", "invalid"],
  ])("bildet den Grund %s auf %s ab", async (reason, error) => {
    const fetch = vi.fn().mockResolvedValue(validation("email", reason));
    expect(await setEmail("x", { fetch })).toEqual({ kind: "invalid", error });
  });

  it("erkennt die Mail-Grenze", async () => {
    const fetch = vi.fn().mockResolvedValue(validation("email", "rate_limited"));
    expect(await setEmail("a@b.de", { fetch })).toEqual({ kind: "rate-limited" });
  });

  it("meldet alles andere als Fehlschlag", async () => {
    expect(await setEmail("a@b.de", { fetch: vi.fn().mockResolvedValue(reply({ code: "internal", params: {} }, 500)) })).toEqual({ kind: "failed" });
    expect(await setEmail("a@b.de", { fetch: vi.fn().mockResolvedValue(validation("email", "neu")) })).toEqual({ kind: "failed" });
    expect(await setEmail("a@b.de", { fetch: vi.fn().mockRejectedValue(new TypeError("offline")) })).toEqual({ kind: "failed" });
  });
});

describe("clearEmail", () => {
  it("liefert den Stand ohne Adresse", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ email: null, email_confirmed: false, push_count: 0 }));
    expect(await clearEmail({ fetch })).toEqual({ kind: "cleared", targets: { email: null, emailConfirmed: false, pushCount: 0 } });
    expect(fetch.mock.calls[0]![0]).toBe("/api/v1/operations/person.clear_email");
  });

  it("meldet einen Fehler", async () => {
    expect(await clearEmail({ fetch: vi.fn().mockResolvedValue(reply({ code: "internal", params: {} }, 500)) })).toEqual({ kind: "failed" });
  });
});

describe("resendConfirmation", () => {
  it("löst person.request_email_confirmation aus", async () => {
    const fetch = vi.fn().mockResolvedValue(reply(wire));
    expect(await resendConfirmation({ fetch })).toEqual({ kind: "sent", targets });
    expect(fetch.mock.calls[0]![0]).toBe("/api/v1/operations/person.request_email_confirmation");
  });

  it("unterscheidet Grenze, veralteten Stand und Fehler", async () => {
    expect(await resendConfirmation({ fetch: vi.fn().mockResolvedValue(validation("email", "rate_limited")) })).toEqual({ kind: "rate-limited" });
    expect(await resendConfirmation({ fetch: vi.fn().mockResolvedValue(validation("email", "already_confirmed")) })).toEqual({ kind: "outdated" });
    expect(await resendConfirmation({ fetch: vi.fn().mockResolvedValue(validation("email", "missing")) })).toEqual({ kind: "outdated" });
    expect(await resendConfirmation({ fetch: vi.fn().mockResolvedValue(reply({ code: "internal", params: {} }, 500)) })).toEqual({ kind: "failed" });
  });
});

describe("Push-Abos", () => {
  const keys = { endpoint: "https://push.example/abc", p256dh: "pk", auth: "au" };

  it("legt ein Abo an und sendet den User-Agent mit", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ id: "s1" }));
    expect(await addSubscription(keys, { fetch })).toEqual({ kind: "added", id: "s1" });
    const body = JSON.parse(fetch.mock.calls[0]![1].body);
    expect(body).toMatchObject(keys);
    expect(body.user_agent).toBe(navigator.userAgent);
  });

  it("erkennt die Grenze von zehn Geräten, alles andere ist ein Fehler", async () => {
    expect(await addSubscription(keys, { fetch: vi.fn().mockResolvedValue(validation("endpoint", "limit_reached")) })).toEqual({ kind: "limit-reached" });
    expect(await addSubscription(keys, { fetch: vi.fn().mockResolvedValue(validation("endpoint", "taken")) })).toEqual({ kind: "failed" });
  });

  it("findet die Abo-ID zum Endpunkt oder null", async () => {
    const fetch = vi.fn().mockResolvedValueOnce(reply({ id: "s1" })).mockResolvedValueOnce(reply({ id: null })).mockResolvedValueOnce(reply({}));
    expect(await findSubscription(keys.endpoint, { fetch })).toBe("s1");
    expect(JSON.parse(fetch.mock.calls[0]![1].body)).toEqual({ endpoint: keys.endpoint });
    expect(await findSubscription(keys.endpoint, { fetch })).toBeNull();
    expect(await findSubscription(keys.endpoint, { fetch })).toBeNull();
  });

  it("entfernt ein Abo; ein unbekanntes gilt als entfernt", async () => {
    const ok = vi.fn().mockResolvedValue(reply({ id: "s1" }));
    expect(await removeSubscription("s1", { fetch: ok })).toEqual({ kind: "removed" });
    expect(JSON.parse(ok.mock.calls[0]![1].body)).toEqual({ id: "s1" });
    expect(await removeSubscription("s1", { fetch: vi.fn().mockResolvedValue(reply({ code: "not_found", params: {} }, 404)) })).toEqual({ kind: "removed" });
    expect(await removeSubscription("s1", { fetch: vi.fn().mockResolvedValue(reply({ code: "internal", params: {} }, 500)) })).toEqual({ kind: "failed" });
  });
});
