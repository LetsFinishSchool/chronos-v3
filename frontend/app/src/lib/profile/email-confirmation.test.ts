import { describe, expect, it, vi } from "vitest";
import { confirmEmail, dropToken, keepToken, pendingToken, tokenFromHash } from "./email-confirmation";

function reply(body: unknown, status = 200): Response {
  return new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } });
}

function memory() {
  const data = new Map<string, string>();
  return {
    getItem: (key: string) => data.get(key) ?? null,
    setItem: (key: string, value: string) => void data.set(key, value),
    removeItem: (key: string) => void data.delete(key),
  };
}

describe("tokenFromHash", () => {
  it.each([
    ["#token=abc-DEF_123", "abc-DEF_123"],
    ["token=abc", "abc"],
    ["#x=1&token=abc", "abc"],
  ])("liest %s", (hash, token) => expect(tokenFromHash(hash)).toBe(token));

  it.each(["", "#", "#token=", "#other=1"])("findet in %j keins", (hash) => expect(tokenFromHash(hash)).toBeUndefined());
});

describe("Zwischenspeicher", () => {
  it("merkt, liefert und löscht das Token", () => {
    const store = memory();
    expect(pendingToken(store)).toBeUndefined();
    keepToken(store, "abc");
    expect(pendingToken(store)).toBe("abc");
    dropToken(store);
    expect(pendingToken(store)).toBeUndefined();
  });

  it("verträgt fehlenden oder werfenden Speicher", () => {
    const broken = {
      getItem: () => {
        throw new Error("gesperrt");
      },
      setItem: () => {
        throw new Error("gesperrt");
      },
      removeItem: () => {
        throw new Error("gesperrt");
      },
    };
    for (const store of [undefined, broken]) {
      expect(() => keepToken(store, "abc")).not.toThrow();
      expect(pendingToken(store)).toBeUndefined();
      expect(() => dropToken(store)).not.toThrow();
    }
  });
});

describe("confirmEmail", () => {
  it("sendet das Token und meldet Erfolg", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({}));
    expect(await confirmEmail("abc", { fetch })).toBe("confirmed");
    expect(fetch.mock.calls[0]![0]).toBe("/api/v1/operations/person.confirm_email");
    expect(JSON.parse(fetch.mock.calls[0]![1].body)).toEqual({ token: "abc" });
  });

  it.each([
    ["fremd oder unbekannt", reply({ code: "not_found", params: {} }, 404)],
    ["benutzt", reply({ code: "validation_error", params: { field: "token", reason: "used" } }, 400)],
    ["abgelaufen", reply({ code: "validation_error", params: { field: "token", reason: "expired" } }, 400)],
    ["Adresse geändert", reply({ code: "validation_error", params: { field: "token", reason: "address_changed" } }, 400)],
  ])("%s ist ungültig", async (_name, response) => {
    expect(await confirmEmail("abc", { fetch: vi.fn().mockResolvedValue(response) })).toBe("invalid");
  });

  it.each([
    ["Serverfehler", () => Promise.resolve(reply({ code: "internal", params: {} }, 500))],
    ["Netzfehler", () => Promise.reject(new TypeError("offline"))],
    ["anderes Feld", () => Promise.resolve(reply({ code: "validation_error", params: { field: "email" } }, 400))],
  ])("%s ist gescheitert", async (_name, respond) => {
    expect(await confirmEmail("abc", { fetch: vi.fn().mockImplementation(respond) })).toBe("failed");
  });
});
