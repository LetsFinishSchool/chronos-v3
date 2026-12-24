import { afterEach, describe, expect, it, vi } from "vitest";
import { detectPush, disablePush, enablePush, type PushBrowser, type PushManagerLike, type PushSubscriptionLike } from "#lib/notifications/push";

function reply(body: unknown, status = 200): Response {
  return new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } });
}

const ENDPOINT = "https://push.example/abc";
const KEY = "BEl62iUYgUivxIkv69yViEuiBIa-Ib9-SkvMeAtA3LFgDzkrxZJjSgSnfckjBJuBkr3qBUYIHBQFLXYp5Nksh8U";

function subscription(unsubscribe = vi.fn().mockResolvedValue(true)): PushSubscriptionLike {
  return { endpoint: ENDPOINT, toJSON: () => ({ keys: { p256dh: "pk", auth: "au" } }), unsubscribe };
}

function browser(overrides: Partial<PushBrowser> & { push?: Partial<PushManagerLike>; permission?: NotificationPermission; asked?: NotificationPermission } = {}): PushBrowser {
  const { push, permission = "default", asked = "granted", ...rest } = overrides;
  const manager: PushManagerLike = { getSubscription: async () => null, subscribe: async () => subscription(), ...push };
  return {
    userAgent: "Mozilla/5.0 (X11; Linux x86_64) Chrome/130",
    maxTouchPoints: 0,
    standalone: false,
    api: { ready: async () => ({ pushManager: manager }), permission: () => permission, requestPermission: async () => asked },
    ...rest,
  };
}

afterEach(() => vi.unstubAllGlobals());

function stubFetch(...answers: Response[]) {
  const fetch = vi.fn();
  for (const answer of answers) fetch.mockResolvedValueOnce(answer);
  vi.stubGlobal("fetch", fetch);
  return fetch;
}

describe("detectPush", () => {
  it("fehlende API: nicht unterstützt", async () => {
    expect(await detectPush(browser({ api: undefined }))).toEqual({ kind: "unsupported" });
  });

  it.each([
    ["iPhone", "Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X)", 5],
    ["iPad als Mac", "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)", 5],
  ])("%s im Browser-Tab: App installieren, auch wenn die API fehlt", async (_name, userAgent, maxTouchPoints) => {
    expect(await detectPush(browser({ userAgent, maxTouchPoints, api: undefined }))).toEqual({ kind: "ios-install" });
  });

  it("iPhone in der installierten App prüft weiter", async () => {
    const result = await detectPush(browser({ userAgent: "iPhone", standalone: true }));
    expect(result).toEqual({ kind: "off" });
  });

  it("ein Mac ohne Touch ist kein iOS", async () => {
    expect(await detectPush(browser({ userAgent: "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)", maxTouchPoints: 0 }))).toEqual({ kind: "off" });
  });

  it("verweigerte Berechtigung", async () => {
    expect(await detectPush(browser({ permission: "denied" }))).toEqual({ kind: "denied" });
  });

  it("ohne Abo im Browser: aus, ohne den Server zu fragen", async () => {
    const fetch = stubFetch();
    expect(await detectPush(browser())).toEqual({ kind: "off" });
    expect(fetch).not.toHaveBeenCalled();
  });

  it("Abo im Browser und beim Server: aktiv mit der Kennung", async () => {
    const fetch = stubFetch(reply({ id: "s1" }));
    const result = await detectPush(browser({ push: { getSubscription: async () => subscription() } }));
    expect(result).toEqual({ kind: "active", subscriptionId: "s1" });
    expect(JSON.parse(fetch.mock.calls[0]![1].body)).toEqual({ endpoint: ENDPOINT });
  });

  it("Abo im Browser, dem Server unbekannt: aus", async () => {
    stubFetch(reply({ id: null }));
    expect(await detectPush(browser({ push: { getSubscription: async () => subscription() } }))).toEqual({ kind: "off" });
  });

  it("ein Serverfehler beim Abgleich wird weitergereicht", async () => {
    stubFetch(reply({ code: "internal", params: {} }, 500));
    await expect(detectPush(browser({ push: { getSubscription: async () => subscription() } }))).rejects.toMatchObject({ code: "internal" });
  });

  it("wirft, wenn der Service Worker nie bereit wird", async () => {
    vi.useFakeTimers();
    try {
      const pending = browser();
      pending.api!.ready = () => new Promise(() => {});
      const result = expect(detectPush(pending)).rejects.toThrow("timeout");
      await vi.advanceTimersByTimeAsync(5000);
      await result;
    } finally {
      vi.useRealTimers();
    }
  });
});

describe("enablePush", () => {
  it("fragt nach der Erlaubnis, abonniert mit dem Schlüssel und legt das Abo an", async () => {
    const fetch = stubFetch(reply({ label: null, vapidPublicKey: KEY }), reply({ id: "s9" }));
    const subscribe = vi.fn().mockResolvedValue(subscription());
    expect(await enablePush(browser({ push: { subscribe } }))).toEqual({ kind: "enabled", subscriptionId: "s9" });
    const options = subscribe.mock.calls[0]![0];
    expect(options.userVisibleOnly).toBe(true);
    expect(options.applicationServerKey).toHaveLength(65);
    expect(options.applicationServerKey[0]).toBe(4);
    expect(JSON.parse(fetch.mock.calls[1]![1].body)).toMatchObject({ endpoint: ENDPOINT, p256dh: "pk", auth: "au" });
  });

  it("fragt die Erlaubnis vor jedem anderen Aufruf, damit die Benutzeraktion gilt", async () => {
    const order: string[] = [];
    const fetch = vi.fn().mockImplementation(async () => (order.push("instance"), reply({ label: null, vapidPublicKey: KEY })));
    vi.stubGlobal("fetch", fetch);
    const b = browser({ push: { subscribe: async () => (order.push("subscribe"), subscription()) } });
    b.api!.requestPermission = async () => (order.push("ask"), "granted");
    await enablePush(b);
    expect(order.slice(0, 2)).toEqual(["ask", "instance"]);
  });

  it("verweigert: kein Abo, keine Anfrage", async () => {
    const fetch = stubFetch();
    const subscribe = vi.fn();
    expect(await enablePush(browser({ asked: "denied", push: { subscribe } }))).toEqual({ kind: "denied" });
    expect(subscribe).not.toHaveBeenCalled();
    expect(fetch).not.toHaveBeenCalled();
  });

  it("zurückgenommene Abfrage ist kein Fehler", async () => {
    expect(await enablePush(browser({ asked: "default" }))).toEqual({ kind: "dismissed" });
  });

  it("ohne Schlüssel am Server: Fehler", async () => {
    stubFetch(reply({ label: null }));
    expect(await enablePush(browser())).toEqual({ kind: "failed" });
  });

  it("Grenze erreicht: das Browser-Abo wird wieder abgemeldet", async () => {
    stubFetch(reply({ label: null, vapidPublicKey: KEY }), reply({ code: "validation_error", params: { field: "endpoint", reason: "limit_reached" } }, 422));
    const unsubscribe = vi.fn().mockResolvedValue(true);
    expect(await enablePush(browser({ push: { subscribe: async () => subscription(unsubscribe) } }))).toEqual({ kind: "limit-reached" });
    expect(unsubscribe).toHaveBeenCalledOnce();
  });

  it("Fehler beim Abonnieren oder Speichern: failed", async () => {
    stubFetch(reply({ label: null, vapidPublicKey: KEY }));
    expect(await enablePush(browser({ push: { subscribe: async () => Promise.reject(new Error("push service")) } }))).toEqual({ kind: "failed" });
    stubFetch(reply({ label: null, vapidPublicKey: KEY }), reply({ code: "internal", params: {} }, 500));
    const unsubscribe = vi.fn().mockResolvedValue(true);
    expect(await enablePush(browser({ push: { subscribe: async () => subscription(unsubscribe) } }))).toEqual({ kind: "failed" });
    expect(unsubscribe).toHaveBeenCalledOnce();
  });
});

describe("disablePush", () => {
  it("entfernt das Abo beim Server und meldet es im Browser ab", async () => {
    const fetch = stubFetch(reply({ id: "s1" }));
    const unsubscribe = vi.fn().mockResolvedValue(true);
    expect(await disablePush("s1", browser({ push: { getSubscription: async () => subscription(unsubscribe) } }))).toBe("removed");
    expect(JSON.parse(fetch.mock.calls[0]![1].body)).toEqual({ id: "s1" });
    expect(unsubscribe).toHaveBeenCalledOnce();
  });

  it("Serverfehler: das Browser-Abo bleibt für einen neuen Versuch", async () => {
    stubFetch(reply({ code: "internal", params: {} }, 500));
    const unsubscribe = vi.fn();
    expect(await disablePush("s1", browser({ push: { getSubscription: async () => subscription(unsubscribe) } }))).toBe("failed");
    expect(unsubscribe).not.toHaveBeenCalled();
  });

  it("ein Fehler beim Abmelden im Browser ändert nichts am Ergebnis", async () => {
    stubFetch(reply({ id: "s1" }));
    const unsubscribe = vi.fn().mockRejectedValue(new Error("weg"));
    expect(await disablePush("s1", browser({ push: { getSubscription: async () => subscription(unsubscribe) } }))).toBe("removed");
  });
});
