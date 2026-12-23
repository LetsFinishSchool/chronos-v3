import { describe, expect, it } from "vitest";
import { blockView, rowBadge } from "./response-state";

const now = Date.parse("2026-12-14T12:00:00Z");
const future = "2026-12-14T18:00:00Z";
const meeting = { kind: "meeting", status: "planned", starts_at: future } as const;

describe("blockView", () => {
  it("lässt Antworten vor Beginn zu, ohne und mit gegebener Antwort", () => {
    expect(blockView(meeting, null, now)).toEqual({ kind: "editable" });
    expect(blockView(meeting, "accepted", now)).toEqual({ kind: "editable" });
    expect(blockView(meeting, "declined", now)).toEqual({ kind: "editable" });
  });

  it("zeigt bei „Nur Zeitpunkt“ keinen Block, auch nicht für abgesagte oder begonnene", () => {
    expect(blockView({ ...meeting, kind: "deadline" }, null, now)).toEqual({ kind: "hidden" });
    expect(blockView({ kind: "deadline", status: "cancelled", starts_at: future }, null, now)).toEqual({ kind: "hidden" });
    expect(blockView({ kind: "deadline", status: "planned", starts_at: "2026-12-01T10:00:00Z" }, null, now)).toEqual({ kind: "hidden" });
  });

  it("ist nach Beginn nur lesbar und behält die gegebene Antwort", () => {
    const started = { ...meeting, starts_at: "2026-12-14T11:00:00Z" };
    expect(blockView(started, "accepted", now)).toEqual({ kind: "readonly", reason: "started", response: "accepted" });
    expect(blockView(started, null, now)).toEqual({ kind: "readonly", reason: "started", response: null });
  });

  it("gilt genau zum Beginn als begonnen", () => {
    expect(blockView({ ...meeting, starts_at: "2026-12-14T12:00:00Z" }, "declined", now)).toEqual({ kind: "readonly", reason: "started", response: "declined" });
    expect(blockView({ ...meeting, starts_at: "2026-12-14T12:00:01Z" }, "declined", now)).toEqual({ kind: "editable" });
  });

  it("ist bei abgesagtem Termin nur lesbar, auch vor Beginn", () => {
    expect(blockView({ ...meeting, status: "cancelled" }, "declined", now)).toEqual({ kind: "readonly", reason: "cancelled", response: "declined" });
    expect(blockView({ ...meeting, status: "cancelled" }, null, now)).toEqual({ kind: "readonly", reason: "cancelled", response: null });
  });

  it("nennt bei abgesagtem und begonnenem Termin den Grund „abgesagt“", () => {
    expect(blockView({ ...meeting, status: "cancelled", starts_at: "2026-12-14T11:00:00Z" }, null, now)).toMatchObject({ reason: "cancelled" });
  });
});

describe("rowBadge", () => {
  const entry = { ...meeting, my_response: null } as const;

  it("warnt vor Beginn ohne Antwort", () => {
    expect(rowBadge(entry, now)).toEqual({ variant: "warning", key: "response-status-open" });
  });

  it("zeigt vor Beginn die gegebene Antwort", () => {
    expect(rowBadge({ ...entry, my_response: "accepted" }, now)).toEqual({ variant: "success", key: "response-status-yes" });
    expect(rowBadge({ ...entry, my_response: "declined" }, now)).toEqual({ variant: "danger", key: "response-status-no" });
  });

  it("zeigt nach Beginn dieselben Badges, ohne Antwort neutral „Nicht geantwortet“", () => {
    const started = { ...entry, starts_at: "2026-12-14T11:00:00Z" };
    expect(rowBadge(started, now)).toEqual({ variant: "neutral", key: "response-status-none" });
    expect(rowBadge({ ...started, my_response: "accepted" }, now)).toEqual({ variant: "success", key: "response-status-yes" });
    expect(rowBadge({ ...started, my_response: "declined" }, now)).toEqual({ variant: "danger", key: "response-status-no" });
  });

  it("zeigt beim abgesagten Termin kein Antwortbadge, auch mit Antwort", () => {
    expect(rowBadge({ ...entry, status: "cancelled" }, now)).toBeUndefined();
    expect(rowBadge({ ...entry, status: "cancelled", my_response: "accepted" }, now)).toBeUndefined();
  });

  it("zeigt bei „Nur Zeitpunkt“ nichts", () => {
    expect(rowBadge({ ...entry, kind: "deadline" }, now)).toBeUndefined();
    expect(rowBadge({ ...entry, kind: "deadline", my_response: "accepted" }, now)).toBeUndefined();
  });
});
