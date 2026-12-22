import { describe, expect, it } from "vitest";
import { blockView } from "./response-state";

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
