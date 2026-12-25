import { describe, expect, it, vi } from "vitest";
import { ApiError } from "../src/client.js";
import { createJoinClient, createJoinStash, JOIN_STASH_MAX_AGE_MS, joinFailure, type StashStore } from "../src/join.js";

function json(body: unknown, status = 200): Response {
  return new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } });
}

function memoryStore(): StashStore & { data: Map<string, string> } {
  const data = new Map<string, string>();
  return {
    data,
    getItem: (key) => data.get(key) ?? null,
    setItem: (key, value) => void data.set(key, value),
    removeItem: (key) => void data.delete(key),
  };
}

describe("createJoinStash", () => {
  it("gibt das Token einmal zurück und löscht es dabei", () => {
    const store = memoryStore();
    const stash = createJoinStash(store);
    stash.keep("tok-1");
    expect(store.data.size).toBe(1);
    expect(stash.take()).toBe("tok-1");
    expect(store.data.size).toBe(0);
    expect(stash.take()).toBeUndefined();
  });

  it("drop löscht ohne zu lesen", () => {
    const store = memoryStore();
    const stash = createJoinStash(store);
    stash.keep("tok-1");
    stash.drop();
    expect(store.data.size).toBe(0);
  });

  it("verwirft ein abgelaufenes Token, löscht es aber trotzdem", () => {
    const store = memoryStore();
    let time = 1_000;
    const stash = createJoinStash(store, () => time);
    stash.keep("tok-1");
    time += JOIN_STASH_MAX_AGE_MS + 1;
    expect(stash.take()).toBeUndefined();
    expect(store.data.size).toBe(0);
  });

  it("nimmt ein Token an der Altersgrenze noch an", () => {
    let time = 1_000;
    const stash = createJoinStash(memoryStore(), () => time);
    stash.keep("tok-1");
    time += JOIN_STASH_MAX_AGE_MS;
    expect(stash.take()).toBe("tok-1");
  });

  it("ignoriert beschädigte Einträge und löscht sie", () => {
    for (const raw of ["kein json", "null", '{"token":"x"}', '{"token":"","at":1}', '{"token":5,"at":1}']) {
      const store = memoryStore();
      store.data.set("chronos.join-token", raw);
      expect(createJoinStash(store, () => 1).take()).toBeUndefined();
      expect(store.data.size).toBe(0);
    }
  });

  it("übersteht einen gesperrten oder fehlenden Speicher", () => {
    const broken: StashStore = {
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
    for (const stash of [createJoinStash(broken), createJoinStash(undefined)]) {
      expect(() => stash.keep("tok")).not.toThrow();
      expect(stash.take()).toBeUndefined();
      expect(() => stash.drop()).not.toThrow();
    }
  });
});

describe("joinFailure", () => {
  it("ordnet Fehler den Ansichten zu", () => {
    expect(joinFailure(new ApiError("not_found", 404))).toBe("invalid_link");
    expect(joinFailure(new ApiError("unauthenticated", 401))).toBe("signed_out");
    expect(joinFailure(new ApiError("validation_error", 422, { params: { field: "token", reason: "guests_only" } }))).toBe("guests_only");
    expect(joinFailure(new ApiError("validation_error", 422, { params: { field: "name", reason: "guests_only" } }))).toBe("unavailable");
    expect(joinFailure(new ApiError("internal", 500))).toBe("unavailable");
    expect(joinFailure(new ApiError("network"))).toBe("unavailable");
    expect(joinFailure(new Error("x"))).toBe("unavailable");
  });
});

describe("createJoinClient", () => {
  it("account: nicht angemeldet, ohne das Profil zu laden", async () => {
    const fetch = vi.fn(async () => json({ authenticated: false }));
    expect(await createJoinClient({ fetch }).account()).toEqual({ signedIn: false });
    expect(fetch).toHaveBeenCalledTimes(1);
  });

  it("account: angemeldet mit Namen aus dem Profil", async () => {
    const fetch = vi.fn(async (input: string) =>
      input.endsWith("/api/v1/session") ? json({ authenticated: true }) : json({ display_name: "Anna Albrecht", language: null }),
    );
    expect(await createJoinClient({ fetch }).account()).toEqual({ signedIn: true, name: "Anna Albrecht" });
  });

  it("account: ein Fehler gilt als nicht angemeldet", async () => {
    expect(await createJoinClient({ fetch: async () => json({ code: "internal", params: {} }, 500) }).account()).toEqual({ signedIn: false });
    const profileFails = async (input: string) =>
      input.endsWith("/api/v1/session") ? json({ authenticated: true }) : json({ code: "internal", params: {} }, 500);
    expect(await createJoinClient({ fetch: profileFails }).account()).toEqual({ signedIn: false });
  });

  it("preview und redeem rufen die Operationen mit dem Token", async () => {
    const calls: { url: string; body: unknown }[] = [];
    const fetch = async (url: string, init?: RequestInit) => {
      calls.push({ url, body: JSON.parse(String(init?.body)) });
      return url.endsWith("team_link.preview") ? json({ team_name: "Verband Mitte", guests_only: true }) : json({ team_id: "t-1", joined: false });
    };
    const client = createJoinClient({ fetch });
    expect(await client.preview("tok")).toEqual({ teamName: "Verband Mitte", guestsOnly: true });
    expect(await client.redeem("tok")).toEqual({ teamId: "t-1", joined: false });
    expect(calls).toEqual([
      { url: "/api/v1/operations/team_link.preview", body: { token: "tok" } },
      { url: "/api/v1/operations/team_link.redeem", body: { token: "tok" } },
    ]);
  });

  it("preview wirft den Fehler des Servers weiter", async () => {
    const client = createJoinClient({ fetch: async () => json({ code: "not_found", params: {} }, 404) });
    await expect(client.preview("tok")).rejects.toMatchObject({ code: "not_found" });
  });
});
