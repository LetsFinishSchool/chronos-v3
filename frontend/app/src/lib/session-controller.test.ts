import { describe, expect, it, vi } from "vitest";
import type { KeyValueStore } from "#lib/auth";
import { createSessionController, type SessionStatus } from "#lib/session-controller";

function setup(options: { authenticated?: boolean; fetchFails?: boolean; url?: string; storeWorks?: boolean } = {}) {
  const data = new Map<string, string>();
  const store: KeyValueStore = {
    getItem: (key) => data.get(key) ?? null,
    setItem: (key, value) => void data.set(key, value),
    removeItem: (key) => void data.delete(key),
  };
  let status: SessionStatus = "loading";
  let time = 1_000_000;
  const navigate = vi.fn();
  const controller = createSessionController({
    store: options.storeWorks === false ? undefined : store,
    now: () => time,
    currentUrl: () => new URL(options.url ?? "https://chronos.test/teams?x=1"),
    navigate,
    fetchSession: options.fetchFails
      ? () => Promise.reject(new Error("offline"))
      : () => Promise.resolve({ authenticated: options.authenticated ?? false }),
    setStatus: (next) => {
      status = next;
    },
    status: () => status,
  });
  return { controller, navigate, data, status: () => status, advance: (ms: number) => (time += ms) };
}

describe("load", () => {
  it("angemeldet: signed-in und der Anmeldeversuch ist erledigt", async () => {
    const s = setup({ authenticated: true });
    s.controller.startLogin();
    await s.controller.load();
    expect(s.status()).toBe("signed-in");
    expect(s.data.has("chronos.login-attempt")).toBe(false);
  });

  it("abgemeldet: signed-out", async () => {
    const s = setup();
    await s.controller.load();
    expect(s.status()).toBe("signed-out");
  });

  it("nach „Abmelden“ ohne Sitzung: ended, einmalig", async () => {
    const s = setup();
    s.controller.startLogout();
    await s.controller.load();
    expect(s.status()).toBe("ended");
    await s.controller.load();
    expect(s.status()).toBe("signed-out");
  });

  it("Fehler bei der Abfrage: signed-out", async () => {
    const s = setup({ fetchFails: true });
    await s.controller.load();
    expect(s.status()).toBe("signed-out");
  });
});

describe("unauthenticated", () => {
  it("leitet genau einmal auf die Anmeldung mit dem aktuellen Pfad weiter", () => {
    const s = setup();
    s.controller.unauthenticated();
    s.controller.unauthenticated();
    s.controller.unauthenticated();
    expect(s.navigate).toHaveBeenCalledTimes(1);
    expect(s.navigate).toHaveBeenCalledWith("/auth/login?return_to=%2Fteams%3Fx%3D1");
    expect(s.status()).toBe("redirecting");
  });

  it("zeigt nach der Rückkehr mit weiterem 401 „Sitzung beendet“ statt einer Schleife", () => {
    const s = setup();
    s.controller.unauthenticated();
    // Neue Seite nach der Rückkehr: der Zustand der Seite ist weg, der Speicher bleibt.
    const returned = setup();
    returned.data.set("chronos.login-attempt", s.data.get("chronos.login-attempt")!);
    returned.controller.unauthenticated();
    expect(returned.navigate).not.toHaveBeenCalled();
    expect(returned.status()).toBe("ended");
  });

  it("leitet nach Ablauf der Frist wieder einmal weiter", () => {
    const s = setup();
    s.controller.unauthenticated();
    const later = setup();
    later.data.set("chronos.login-attempt", String(1_000_000 - 11 * 60 * 1000));
    later.controller.unauthenticated();
    expect(later.navigate).toHaveBeenCalledOnce();
  });

  it("leitet nicht weiter, wenn sich der Versuch nicht merken lässt", () => {
    const s = setup({ storeWorks: false });
    s.controller.unauthenticated();
    expect(s.navigate).not.toHaveBeenCalled();
    expect(s.status()).toBe("ended");
  });

  it("nach „Erneut anmelden“ (startLogin) führt ein weiteres 401 zu ended", () => {
    const s = setup();
    s.controller.startLogin();
    s.controller.unauthenticated();
    expect(s.navigate).not.toHaveBeenCalled();
  });
});
