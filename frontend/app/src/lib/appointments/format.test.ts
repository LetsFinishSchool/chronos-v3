import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { Appointment } from "#lib/appointments/api";
import { dateText, groupAppointments, timeText } from "#lib/appointments/format";
import { setLanguage } from "#lib/i18n";

// Die Erkennung folgt `navigator.languages`; in der CI steht dort Englisch.
beforeEach(() => setLanguage("de"));
afterEach(() => setLanguage("de"));

function meeting(startsAt: string, endsAt: string | null, startsLocal: string, endsLocal: string | null, zone = "Europe/Berlin"): Appointment {
  return {
    id: startsAt,
    team_id: "t",
    team_name: "Team",
    title: "Titel",
    location: "",
    kind: endsAt ? "meeting" : "deadline",
    status: "planned",
    starts_at: startsAt,
    ends_at: endsAt,
    starts_local: startsLocal,
    ends_local: endsLocal,
    time_zone: zone,
  };
}

describe("timeText", () => {
  it("zeigt im Winter die Zeit in MEZ (UTC+1)", () => {
    const winter = meeting("2026-12-14T18:00:00Z", "2026-12-14T20:00:00Z", "2026-12-14T19:00:00", "2026-12-14T21:00:00");
    expect(timeText(winter)).toBe("19:00 – 21:00 Uhr");
  });

  it("zeigt im Sommer dieselbe Ortszeit in MESZ (UTC+2)", () => {
    const summer = meeting("2026-07-13T17:00:00Z", "2026-07-13T19:00:00Z", "2026-07-13T19:00:00", "2026-07-13T21:00:00");
    expect(timeText(summer)).toBe("19:00 – 21:00 Uhr");
  });

  it("rechnet nicht auf die Zeitzone des Rechners, sondern auf die des Termins", () => {
    const newYork = meeting("2026-07-13T23:00:00Z", "2026-07-14T01:00:00Z", "2026-07-13T19:00:00", "2026-07-13T21:00:00", "America/New_York");
    expect(timeText(newYork)).toBe("19:00 – 21:00 Uhr");
  });

  it("zeigt eine Frist als Zeitpunkt", () => {
    expect(timeText(meeting("2026-12-16T22:59:00Z", null, "2026-12-16T23:59:00", null))).toBe("23:59 Uhr");
  });

  it("nennt bei einem Ende an anderem Tag Wochentag und Datum des Endes", () => {
    const camp = meeting("2026-12-17T17:00:00Z", "2026-12-20T13:00:00Z", "2026-12-17T18:00:00", "2026-12-20T14:00:00");
    expect(timeText(camp)).toBe("18:00 Uhr – So., 20.12., 14:00 Uhr");
  });

  it("nennt im Detail an beiden Enden den Wochentag", () => {
    const camp = meeting("2026-12-18T17:00:00Z", "2026-12-20T13:00:00Z", "2026-12-18T18:00:00", "2026-12-20T14:00:00");
    expect(timeText(camp, true)).toBe("Fr 18:00 – So 14:00 Uhr");
  });

  it("lässt in Englisch „Uhr“ weg und folgt der Zeitangabe der Sprache", () => {
    setLanguage("en");
    expect(timeText(meeting("2026-12-14T18:00:00Z", "2026-12-14T20:00:00Z", "2026-12-14T19:00:00", "2026-12-14T21:00:00"))).toBe("07:00 PM – 09:00 PM");
  });
});

describe("dateText", () => {
  const now = new Date("2026-12-14T08:00:00Z");

  it("nennt Wochentag, Tag und Monat ohne Jahr im laufenden Jahr", () => {
    expect(dateText(meeting("2026-12-14T18:00:00Z", "2026-12-14T20:00:00Z", "2026-12-14T19:00:00", "2026-12-14T21:00:00"), now)).toBe("Montag, 14. Dezember");
  });

  it("ergänzt das Jahr in einem anderen Jahr", () => {
    expect(dateText(meeting("2027-01-07T18:00:00Z", "2027-01-07T20:00:00Z", "2027-01-07T19:00:00", "2027-01-07T21:00:00"), now)).toBe("Donnerstag, 7. Januar 2027");
  });

  it("zeigt mehrtägige Termine als Bereich", () => {
    const camp = meeting("2026-12-18T17:00:00Z", "2026-12-20T13:00:00Z", "2026-12-18T18:00:00", "2026-12-20T14:00:00");
    expect(dateText(camp, now)).toBe("Freitag, 18. – Sonntag, 20. Dezember");
  });
});

describe("groupAppointments", () => {
  // Montag, der 14. Dezember 2026, 10:00 in Berlin.
  const now = new Date("2026-12-14T09:00:00Z");
  const at = (day: string) => meeting(`${day}T17:00:00Z`, `${day}T18:00:00Z`, `${day}T18:00:00`, `${day}T19:00:00`);

  it("teilt Kommende in diese Woche, nächste Woche und Monate", () => {
    const groups = groupAppointments([at("2026-12-14"), at("2026-12-20"), at("2026-12-21"), at("2026-12-27"), at("2026-12-28"), at("2027-01-07"), at("2027-01-30")], true, now);
    expect(groups.map((group) => [group.label, group.items.length])).toEqual([
      ["Diese Woche", 2],
      ["Nächste Woche", 2],
      ["Dezember", 1],
      ["Januar 2027", 2],
    ]);
  });

  it("zählt ein schon begonnenes Treffen früherer Wochen zu dieser Woche", () => {
    expect(groupAppointments([at("2026-12-10")], true, now).map((group) => group.label)).toEqual(["Diese Woche"]);
  });

  it("teilt Vergangene in letzte Woche, Vorletzte Woche und Monate", () => {
    const groups = groupAppointments([at("2026-12-13"), at("2026-12-07"), at("2026-12-06"), at("2026-11-30"), at("2026-11-29"), at("2026-11-16")], false, now);
    expect(groups.map((group) => [group.label, group.items.length])).toEqual([
      ["Letzte Woche", 2],
      ["Vorletzte Woche", 2],
      ["November", 2],
    ]);
  });

  it("bestimmt die Woche in der Zeitzone des Termins", () => {
    // Sonntag 23:30 UTC ist in Berlin schon Montag der nächsten Woche.
    const late = meeting("2026-12-20T23:30:00Z", "2026-12-21T00:30:00Z", "2026-12-21T00:30:00", "2026-12-21T01:30:00");
    expect(groupAppointments([late], true, now).map((group) => group.label)).toEqual(["Nächste Woche"]);
  });

  it("führt Termine mit gleichem Schlüssel auch bei verschränkten Zeitzonen in einer Gruppe zusammen", () => {
    const berlin = meeting("2026-12-21T00:30:00Z", "2026-12-21T01:30:00Z", "2026-12-21T01:30:00", "2026-12-21T02:30:00");
    const newYork = meeting("2026-12-21T02:00:00Z", "2026-12-21T03:00:00Z", "2026-12-20T21:00:00", "2026-12-20T22:00:00", "America/New_York");
    const again = meeting("2026-12-21T04:00:00Z", "2026-12-21T05:00:00Z", "2026-12-21T05:00:00", "2026-12-21T06:00:00");
    const groups = groupAppointments([berlin, newYork, again], true, now);
    expect(groups.map((group) => group.key)).toEqual([...new Set(groups.map((group) => group.key))]);
    expect(groups.flatMap((group) => group.items)).toHaveLength(3);
  });

  it("benennt Monate in der Sprache der Oberfläche", () => {
    setLanguage("en");
    expect(groupAppointments([at("2027-01-07")], true, now).map((group) => group.label)).toEqual(["January 2027"]);
  });
});
