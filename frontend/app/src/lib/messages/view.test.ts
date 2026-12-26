import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { setLanguage } from "#lib/i18n";
import { isLocked, messageTime, systemView } from "#lib/messages/view";

const resolvedOptions = Intl.DateTimeFormat.prototype.resolvedOptions;

beforeEach(() => {
  setLanguage("de");
  vi.spyOn(Intl.DateTimeFormat.prototype, "resolvedOptions").mockImplementation(function (this: Intl.DateTimeFormat) {
    return { ...resolvedOptions.call(this), timeZone: "Europe/Berlin" };
  });
});
afterEach(() => vi.restoreAllMocks());

describe("messageTime", () => {
  const now = new Date("2026-12-14T12:00:00Z");

  it("zeigt heute nur die Uhrzeit in der Zone der Person", () => {
    expect(messageTime("2026-12-14T07:40:00Z", "Europe/Berlin", now)).toBe("08:40");
  });

  it("zeigt früher Wochentag, Datum und Uhrzeit", () => {
    expect(messageTime("2026-12-11T17:12:00Z", "Europe/Berlin", now)).toMatch(/Fr.*11.*Dez.*18:12/);
  });

  it("rechnet den Tag in der Zone der Person, nicht in UTC", () => {
    expect(messageTime("2026-12-14T22:30:00Z", "Europe/Berlin", new Date("2026-12-14T23:30:00Z"))).toMatch(/Mo.*14.*Dez.*23:30/);
  });
});

describe("systemView", () => {
  it("beschreibt Entfallen und Wiederaufnahme", () => {
    expect(systemView({ params: { type: "cancelled" } })).toEqual({ icon: "cancelled", lines: [{ text: "Termin entfällt" }] });
    expect(systemView({ params: { type: "reinstated" } })).toEqual({ icon: "reinstated", lines: [{ text: "Termin findet wieder statt" }] });
  });

  it("nennt bei einer Zeitänderung alte und neue Zeit in der Zone des Termins mit Zonenname", () => {
    const view = systemView({
      params: {
        type: "updated",
        time: { starts_at: "2026-12-15T18:30:00Z", ends_at: "2026-12-15T20:00:00Z", previous_starts_at: "2026-12-14T18:00:00Z", previous_ends_at: "2026-12-14T20:00:00Z", time_zone: "Europe/Berlin" },
      },
    });
    expect(view?.icon).toBe("moved");
    expect(view?.lines[0]?.text).toMatch(/^Termin verschoben: .*14.*19:00 – 21:00 → .*15.*19:30 – 21:00 \(Europe\/Berlin\)$/);
  });

  it("nennt bei einer Ortsänderung beide Orte, ohne alten Ort nur den neuen", () => {
    expect(systemView({ params: { type: "updated", location: { location: "Pfarrsaal", previous_location: "Gemeindehaus" } } })?.lines).toEqual([{ text: "Ort geändert: Gemeindehaus → Pfarrsaal" }]);
    expect(systemView({ params: { type: "updated", location: { location: "Pfarrsaal", previous_location: null } } })?.lines).toEqual([{ text: "Ort geändert: Pfarrsaal" }]);
  });

  it("zeigt Zeit und Ort in einer Nachricht, mit dem Symbol der Zeit", () => {
    const view = systemView({
      params: {
        type: "updated",
        time: { starts_at: "2026-12-15T18:00:00Z", ends_at: null, previous_starts_at: "2026-12-14T18:00:00Z", previous_ends_at: null, time_zone: "Europe/Berlin" },
        location: { location: "Pfarrsaal", previous_location: null },
      },
    });
    expect(view?.icon).toBe("moved");
    expect(view?.lines).toHaveLength(2);
  });

  it("liefert null bei unbekannten oder leeren Parametern", () => {
    expect(systemView({ params: null })).toBeNull();
    expect(systemView({ params: { type: "other" } })).toBeNull();
    expect(systemView({ params: { type: "updated" } })).toBeNull();
  });
});

describe("isLocked", () => {
  const base = { status: "planned" as const, starts_at: "2026-12-14T18:00:00Z", ends_at: "2026-12-14T20:00:00Z" };

  it("sperrt abgesagte Termine", () => {
    expect(isLocked({ ...base, status: "cancelled" }, new Date("2026-12-14T10:00:00Z"))).toBe(true);
  });

  it("sperrt erst, wenn das Ende erreicht ist; ein laufender Termin nimmt noch an", () => {
    expect(isLocked(base, new Date("2026-12-14T19:00:00Z"))).toBe(false);
    expect(isLocked(base, new Date("2026-12-14T20:00:01Z"))).toBe(true);
  });

  it("nimmt ohne Ende den Beginn", () => {
    expect(isLocked({ ...base, ends_at: null }, new Date("2026-12-14T18:00:01Z"))).toBe(true);
  });
});
