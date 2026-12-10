import { describe, expect, it } from "vitest";
import {
  clearLoginAttempt,
  consumeSignedOut,
  LOGIN_ATTEMPT_TTL_MS,
  loginRecentlyStarted,
  loginUrl,
  markLoginStarted,
  markSignedOut,
  returnPath,
  type KeyValueStore,
} from "#lib/auth";

function memoryStore(): KeyValueStore & { data: Map<string, string> } {
  const data = new Map<string, string>();
  return {
    data,
    getItem: (key) => data.get(key) ?? null,
    setItem: (key, value) => void data.set(key, value),
    removeItem: (key) => void data.delete(key),
  };
}

const throwingStore: KeyValueStore = {
  getItem: () => {
    throw new Error("blockiert");
  },
  setItem: () => {
    throw new Error("blockiert");
  },
  removeItem: () => {
    throw new Error("blockiert");
  },
};

describe("loginUrl", () => {
  it("kodiert den Rückkehrpfad", () => {
    expect(loginUrl("/")).toBe("/auth/login?return_to=%2F");
    expect(loginUrl("/teams?x=1&y=2")).toBe("/auth/login?return_to=%2Fteams%3Fx%3D1%26y%3D2");
  });
});

describe("returnPath", () => {
  it("liefert Pfad und Query", () => {
    expect(returnPath(new URL("https://chronos.test/teams?x=1#top"))).toBe("/teams?x=1");
  });

  it("lässt den Parameter login weg, damit die Meldung nicht zurückkehrt", () => {
    expect(returnPath(new URL("https://chronos.test/?login=failed"))).toBe("/");
    expect(returnPath(new URL("https://chronos.test/?a=1&login=denied"))).toBe("/?a=1");
  });
});

describe("Anmeldeversuch", () => {
  it("gilt direkt nach dem Merken und bis zum Ablauf der Frist", () => {
    const store = memoryStore();
    expect(loginRecentlyStarted(store, 1000)).toBe(false);
    expect(markLoginStarted(store, 1000)).toBe(true);
    expect(loginRecentlyStarted(store, 1000 + LOGIN_ATTEMPT_TTL_MS - 1)).toBe(true);
    expect(loginRecentlyStarted(store, 1000 + LOGIN_ATTEMPT_TTL_MS)).toBe(false);
  });

  it("verschwindet nach clearLoginAttempt", () => {
    const store = memoryStore();
    markLoginStarted(store, 1000);
    clearLoginAttempt(store);
    expect(loginRecentlyStarted(store, 1001)).toBe(false);
  });

  it("ignoriert einen unlesbaren Wert", () => {
    const store = memoryStore();
    store.setItem("chronos.login-attempt", "kaputt");
    expect(loginRecentlyStarted(store, 1000)).toBe(false);
  });

  it("lässt sich ohne Speicher nicht merken, ohne zu werfen", () => {
    expect(markLoginStarted(undefined, 1)).toBe(false);
    expect(markLoginStarted(throwingStore, 1)).toBe(false);
    expect(loginRecentlyStarted(throwingStore, 1)).toBe(false);
    expect(() => clearLoginAttempt(throwingStore)).not.toThrow();
  });
});

describe("Abmeldehinweis", () => {
  it("wird einmal gelesen und dabei gelöscht", () => {
    const store = memoryStore();
    expect(consumeSignedOut(store)).toBe(false);
    markSignedOut(store);
    expect(consumeSignedOut(store)).toBe(true);
    expect(consumeSignedOut(store)).toBe(false);
  });

  it("wirft ohne Speicher nicht", () => {
    expect(() => markSignedOut(throwingStore)).not.toThrow();
    expect(consumeSignedOut(throwingStore)).toBe(false);
    expect(consumeSignedOut(undefined)).toBe(false);
  });
});
