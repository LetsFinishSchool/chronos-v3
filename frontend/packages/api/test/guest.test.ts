import { describe, expect, it, vi } from "vitest";
import { ApiError } from "../src/client.js";
import {
  createGuestClient,
  GuestNameError,
  guestFailure,
  nameProblem,
  returnLinkUrl,
  takeTokenFromFragment,
  tokenFromHash,
} from "../src/guest.js";

function json(body: unknown, status = 200): Response {
  return new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } });
}

describe("tokenFromHash", () => {
  it("liest den Token hinter der Raute", () => {
    expect(tokenFromHash("#abc-DEF_123")).toBe("abc-DEF_123");
  });

  it("liefert nichts für leeres oder fehlendes Fragment", () => {
    expect(tokenFromHash("")).toBeUndefined();
    expect(tokenFromHash("#")).toBeUndefined();
    expect(tokenFromHash("#   ")).toBeUndefined();
  });

  it("löst Prozentkodierung auf und behält ungültige Muster roh", () => {
    expect(tokenFromHash("#a%2Bb")).toBe("a+b");
    expect(tokenFromHash("#a%zz")).toBe("a%zz");
  });
});

describe("takeTokenFromFragment", () => {
  it("entfernt das Fragment per replaceState und behält Pfad und Suche", () => {
    const replaceState = vi.fn();
    const token = takeTokenFromFragment({ hash: "#geheim", pathname: "/gast/", search: "?x=1" }, { replaceState });
    expect(token).toBe("geheim");
    expect(replaceState).toHaveBeenCalledExactlyOnceWith(null, "", "/gast/?x=1");
  });

  it("räumt auch ein leeres Fragment weg, ohne einen Token zu liefern", () => {
    const replaceState = vi.fn();
    expect(takeTokenFromFragment({ hash: "#", pathname: "/gast/", search: "" }, { replaceState })).toBeUndefined();
    expect(replaceState).toHaveBeenCalledExactlyOnceWith(null, "", "/gast/");
  });

  it("rührt die Adresse ohne Fragment nicht an", () => {
    const replaceState = vi.fn();
    expect(takeTokenFromFragment({ hash: "", pathname: "/gast/", search: "" }, { replaceState })).toBeUndefined();
    expect(replaceState).not.toHaveBeenCalled();
  });
});

describe("nameProblem", () => {
  it("verlangt einen Namen nach dem Trimmen", () => {
    expect(nameProblem("")).toBe("empty");
    expect(nameProblem("   ")).toBe("empty");
    expect(nameProblem(" Anna ")).toBeUndefined();
  });

  it("zählt Unicode-Zeichen, nicht Bytes", () => {
    expect(nameProblem("ä".repeat(64))).toBeUndefined();
    expect(nameProblem("😀".repeat(64))).toBeUndefined();
    expect(nameProblem("a".repeat(65))).toBe("too_long");
  });
});

describe("returnLinkUrl", () => {
  it("setzt den Token ins Fragment", () => {
    expect(returnLinkUrl("https://chronos.example", "tok")).toBe("https://chronos.example/gast/zurueck#tok");
  });
});

describe("createGuestClient", () => {
  it("fragt ohne Namen und liefert needs_name", async () => {
    const fetch = vi.fn().mockResolvedValue(json({ state: "needs_name", kind: "appointment", title: "Runde", guests_only: true }));
    await expect(createGuestClient({ fetch }).session("tok")).resolves.toEqual({
      state: "needs_name",
      kind: "appointment",
      title: "Runde",
      guestsOnly: true,
    });
    const [url, init] = fetch.mock.calls[0]!;
    expect(url).toBe("/guest/session");
    expect(init.method).toBe("POST");
    expect(JSON.parse(init.body)).toEqual({ token: "tok" });
  });

  it("sendet den Namen mit und liefert den Rückkehr-Token", async () => {
    const fetch = vi.fn().mockResolvedValue(json({ state: "ready", return_token: "rt" }));
    await expect(createGuestClient({ fetch }).session("tok", "Anna")).resolves.toEqual({ state: "ready", returnToken: "rt" });
    expect(JSON.parse(fetch.mock.calls[0]![1].body)).toEqual({ token: "tok", name: "Anna" });
  });

  it("liefert ready ohne Rückkehr-Token, wenn das Cookie schon gilt", async () => {
    const fetch = vi.fn().mockResolvedValue(json({ state: "ready" }));
    await expect(createGuestClient({ fetch }).session("tok")).resolves.toEqual({ state: "ready" });
  });

  it("bildet einen abgelehnten Namen auf GuestNameError ab", async () => {
    const tooLong = vi.fn().mockResolvedValue(json({ code: "validation_error", params: { field: "name", reason: "too_long" } }, 422));
    await expect(createGuestClient({ fetch: tooLong }).session("tok", "x")).rejects.toMatchObject({ problem: "too_long" });
    const empty = vi.fn().mockResolvedValue(json({ code: "validation_error", params: { field: "name", reason: "empty" } }, 422));
    await expect(createGuestClient({ fetch: empty }).session("tok", "x")).rejects.toBeInstanceOf(GuestNameError);
  });

  it("lässt einen unbekannten Ablehnungsgrund ein allgemeiner Fehler bleiben", async () => {
    const fetch = vi.fn().mockResolvedValue(json({ code: "validation_error", params: { field: "name", reason: "neu" } }, 422));
    await expect(createGuestClient({ fetch }).session("tok", "x")).rejects.toMatchObject({ code: "validation_error" });
  });

  it("wirft eine unlesbare Antwort als invalid_response", async () => {
    const fetch = vi.fn().mockResolvedValue(json({ state: "irgendwas" }));
    await expect(createGuestClient({ fetch }).session("tok")).rejects.toMatchObject({ code: "invalid_response" });
  });

  it("tauscht den Rückkehr-Token", async () => {
    const fetch = vi.fn().mockResolvedValue(json({ state: "ready" }));
    await createGuestClient({ fetch }).returnWithToken("rt");
    const [url, init] = fetch.mock.calls[0]!;
    expect(url).toBe("/guest/return");
    expect(JSON.parse(init.body)).toEqual({ return_token: "rt" });
  });

  it("erzeugt einen neuen Rückkehr-Link", async () => {
    const fetch = vi.fn().mockResolvedValue(json({ return_token: "neu" }));
    await expect(createGuestClient({ fetch }).newReturnLink()).resolves.toBe("neu");
    expect(fetch.mock.calls[0]![0]).toBe("/guest/return-link");
  });

  it("setzt baseUrl vor den Pfad", async () => {
    const fetch = vi.fn().mockResolvedValue(json({ state: "ready" }));
    await createGuestClient({ fetch, baseUrl: "https://example.test" }).session("tok");
    expect(fetch.mock.calls[0]![0]).toBe("https://example.test/guest/session");
  });
});

describe("guestFailure", () => {
  it("zeigt widerrufen, abgelaufen und unbekannt gleich", () => {
    expect(guestFailure(new ApiError("not_found", 404))).toBe("invalid_link");
    expect(guestFailure(new ApiError("unauthenticated", 401))).toBe("invalid_link");
  });

  it("trennt Netz- und Serverfehler davon", () => {
    expect(guestFailure(new ApiError("network"))).toBe("unavailable");
    expect(guestFailure(new ApiError("internal", 500))).toBe("unavailable");
    expect(guestFailure(new Error("x"))).toBe("unavailable");
  });
});
