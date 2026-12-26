import { describe, expect, it, vi } from "vitest";
import { listMessages, PAGE_SIZE, postMessage } from "#lib/messages/api";

function reply(body: unknown, status = 200): Response {
  return new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } });
}

const id = "0190a1b2-0000-7000-8000-000000000042";
const entry = { id: "m1", kind: "user", author: { id: "p1", display_name: "Emma" }, body: "Hallo", params: null, created_at: "2026-12-14T08:40:00Z", deleted: false, mine: false, reported_by_me: false };

describe("listMessages", () => {
  it("fragt die neueste Seite mit der Seitengröße ab", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ messages: [entry], has_older: true, older: "abc" }));
    expect(await listMessages(id, undefined, { fetch })).toEqual({ kind: "found", page: { messages: [entry], hasOlder: true, older: "abc" } });
    expect(fetch.mock.calls[0]![0]).toBe("/api/v1/operations/message.list");
    expect(JSON.parse(fetch.mock.calls[0]![1].body)).toEqual({ appointment_id: id, limit: PAGE_SIZE });
  });

  it("gibt den Cursor der vorigen Seite als before weiter", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ messages: [], has_older: false, older: null }));
    await listMessages(id, "abc", { fetch });
    expect(JSON.parse(fetch.mock.calls[0]![1].body)).toEqual({ appointment_id: id, before: "abc", limit: PAGE_SIZE });
  });

  it("meldet not_found als nicht gefunden", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "not_found" }, 404));
    expect(await listMessages(id, undefined, { fetch })).toEqual({ kind: "not-found" });
  });

  it("wirft bei jedem anderen Fehler", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "internal_error" }, 500));
    await expect(listMessages(id, undefined, { fetch })).rejects.toMatchObject({ code: "internal_error" });
  });
});

describe("postMessage", () => {
  const failure = (params: Record<string, string>) => reply({ code: "validation_error", params }, 422);

  it("liefert den neuen Eintrag", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ ...entry, mine: true }));
    expect(await postMessage(id, "Hallo", { fetch })).toEqual({ kind: "posted", message: { ...entry, mine: true } });
    expect(JSON.parse(fetch.mock.calls[0]![1].body)).toEqual({ appointment_id: id, body: "Hallo" });
  });

  it.each([
    [{ field: "body", reason: "empty" }, { kind: "invalid", reason: "empty" }],
    [{ field: "body", reason: "too_long", max: "2000" }, { kind: "invalid", reason: "too-long" }],
    [{ field: "appointment", reason: "cancelled" }, { kind: "locked", reason: "cancelled" }],
    [{ field: "appointment", reason: "ended" }, { kind: "locked", reason: "ended" }],
  ])("bildet %j ab", async (params, expected) => {
    const fetch = vi.fn().mockResolvedValue(failure(params));
    expect(await postMessage(id, "x", { fetch })).toEqual(expected);
  });

  it("bildet not_found auf gone ab", async () => {
    const fetch = vi.fn().mockResolvedValue(reply({ code: "not_found" }, 404));
    expect(await postMessage(id, "x", { fetch })).toEqual({ kind: "gone" });
  });

  it("behandelt unbekannte Fehler und Netzfehler als failed", async () => {
    expect(await postMessage(id, "x", { fetch: vi.fn().mockResolvedValue(failure({ field: "other", reason: "x" })) })).toEqual({ kind: "failed" });
    expect(await postMessage(id, "x", { fetch: vi.fn().mockResolvedValue(reply({ code: "internal_error" }, 500)) })).toEqual({ kind: "failed" });
    expect(await postMessage(id, "x", { fetch: vi.fn().mockRejectedValue(new TypeError("offline")) })).toEqual({ kind: "failed" });
  });
});
