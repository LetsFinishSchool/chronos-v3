import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Appointment } from "#lib/appointments/api";
import { dateText, groupAppointments, nextAppointment, personPreview, timeLines } from "#lib/appointments/format";
import { instantFromLocal, personZone } from "#lib/appointments/zone";
import { setLanguage } from "#lib/i18n";

// Die Erkennung folgt `navigator.languages`; in der CI steht dort Englisch.
beforeEach(() => {
  setLanguage("de");
  browserZone("Europe/Berlin");
});
afterEach(() => {
  setLanguage("de");
  vi.restoreAllMocks();
});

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
    my_response: null,
  };
}

/** Setzt die Zone des Browsers; `undefined` ist ein Browser, der keine nennt. */
const resolvedOptions = Intl.DateTimeFormat.prototype.resolvedOptions;
function browserZone(zone: string | undefined) {
  vi.spyOn(Intl.DateTimeFormat.prototype, "resolvedOptions").mockImplementation(function (this: Intl.DateTimeFormat) {
    return { ...resolvedOptions.call(this), timeZone: zone as string };
  });
}

describe("timeLines", () => {
  const winter = meeting("2026-12-14T18:00:00Z", "2026-12-14T20:00:00Z", "2026-12-14T19:00:00", "2026-12-14T21:00:00");
  const summer = meeting("2026-07-13T17:00:00Z", "2026-07-13T19:00:00Z", "2026-07-13T19:00:00", "2026-07-13T21:00:00");

  describe("gleiche Zone", () => {
    beforeEach(() => browserZone("Europe/Berlin"));

    it("zeigt im Winter und im Sommer dieselbe Ortszeit ohne Zusatzangabe", () => {
      expect(timeLines(winter)).toEqual({ time: "19:00 – 21:00 Uhr" });
      expect(timeLines(summer)).toEqual({ time: "19:00 – 21:00 Uhr" });
    });

    it("zeigt eine Frist als Zeitpunkt", () => {
      expect(timeLines(meeting("2026-12-16T22:59:00Z", null, "2026-12-16T23:59:00", null))).toEqual({ time: "23:59 Uhr" });
    });

    it("nennt bei einem Ende an anderem Tag Wochentag und Datum des Endes", () => {
      const camp = meeting("2026-12-17T17:00:00Z", "2026-12-20T13:00:00Z", "2026-12-17T18:00:00", "2026-12-20T14:00:00");
      expect(timeLines(camp).time).toBe("18:00 Uhr – So., 20.12., 14:00 Uhr");
    });

    it("nennt im Detail an beiden Enden den Wochentag", () => {
      const camp = meeting("2026-12-18T17:00:00Z", "2026-12-20T13:00:00Z", "2026-12-18T18:00:00", "2026-12-20T14:00:00");
      expect(timeLines(camp, true).time).toBe("Fr 18:00 – So 14:00 Uhr");
    });

    it("lässt in Englisch „Uhr“ weg und folgt der Zeitangabe der Sprache", () => {
      setLanguage("en");
      expect(timeLines(winter)).toEqual({ time: "07:00 PM – 09:00 PM" });
    });
  });

  describe("abweichende Zone", () => {
    it("zeigt die Zeit der Person vorn und die des Termins dahinter", () => {
      browserZone("Europe/London");
      expect(timeLines(winter)).toEqual({ time: "18:00 – 20:00 Uhr", inAppointmentZone: "19:00 – 21:00 Uhr (Europe/Berlin)" });
    });

    it("rechnet nicht mit der Zone des Rechners, sondern mit der des Browsers", () => {
      browserZone("America/New_York");
      const newYork = meeting("2026-07-13T23:00:00Z", "2026-07-14T01:00:00Z", "2026-07-13T19:00:00", "2026-07-13T21:00:00", "America/New_York");
      expect(timeLines(newYork)).toEqual({ time: "19:00 – 21:00 Uhr" });
    });

    it("zeigt eine Frist mit der Zone des Termins", () => {
      browserZone("Europe/London");
      expect(timeLines(meeting("2026-12-16T22:59:00Z", null, "2026-12-16T23:59:00", null))).toEqual({
        time: "22:59 Uhr",
        inAppointmentZone: "23:59 Uhr (Europe/Berlin)",
      });
    });

    it("vergleicht Zeiten, nicht Namen: Zonen mit gleichem Abstand zum Zeitpunkt gelten als gleich, Namen gleicher Winterzeit nicht im Sommer", () => {
      browserZone("Europe/Paris");
      expect(timeLines(winter).inAppointmentZone).toBeUndefined();
      expect(timeLines(summer).inAppointmentZone).toBeUndefined();
      browserZone("Africa/Tunis");
      expect(timeLines(winter).inAppointmentZone).toBeUndefined();
      expect(timeLines(summer).inAppointmentZone).toBe("19:00 – 21:00 Uhr (Europe/Berlin)");
    });

    it("beachtet den Sommerzeitwechsel: Dieselbe Ortszeit in Berlin ist vor und nach der Umstellung ein anderer Zeitpunkt", () => {
      // New York stellt am 8.3. um, Berlin erst am 29.3.: Dazwischen sind es fünf statt sechs Stunden Unterschied.
      browserZone("America/New_York");
      const before = meeting("2026-03-10T18:00:00Z", "2026-03-10T19:00:00Z", "2026-03-10T19:00:00", "2026-03-10T20:00:00");
      const after = meeting("2026-03-31T17:00:00Z", "2026-03-31T18:00:00Z", "2026-03-31T19:00:00", "2026-03-31T20:00:00");
      expect(timeLines(before).time).toBe("14:00 – 15:00 Uhr");
      expect(timeLines(after).time).toBe("13:00 – 14:00 Uhr");
    });

    it("nennt bei Tagwechsel das Datum der Zusatzzeile", () => {
      browserZone("Europe/London");
      const night = meeting("2026-12-14T23:30:00Z", "2026-12-15T01:00:00Z", "2026-12-15T00:30:00", "2026-12-15T02:00:00");
      expect(timeLines(night)).toEqual({ time: "23:30 Uhr – Di., 15.12., 01:00 Uhr", inAppointmentZone: "Di., 15.12., 00:30 – 02:00 Uhr (Europe/Berlin)" });
    });

    it("nennt im Detail bei Tagwechsel das ausgeschriebene Datum", () => {
      browserZone("Europe/London");
      const night = meeting("2026-12-14T23:30:00Z", "2026-12-15T01:00:00Z", "2026-12-15T00:30:00", "2026-12-15T02:00:00");
      expect(timeLines(night, true)).toEqual({
        time: "Mo 23:30 – Di 01:00 Uhr",
        inAppointmentZone: "Dienstag, 15. Dezember, 00:30 – 02:00 Uhr (Europe/Berlin)",
      });
    });

    it("lässt UTC vom Browser als gültige Zone gelten", () => {
      browserZone("UTC");
      expect(timeLines(winter)).toEqual({ time: "18:00 – 20:00 Uhr", inAppointmentZone: "19:00 – 21:00 Uhr (Europe/Berlin)" });
    });
  });

  describe("fehlende Zone des Browsers", () => {
    it.each([undefined, "", "Kein/Zone"])("zeigt jede Zeit in der Zone des Termins samt Zonenname (%s)", (zone) => {
      browserZone(zone);
      expect(timeLines(winter)).toEqual({ time: "19:00 – 21:00 Uhr (Europe/Berlin)" });
      expect(personZone()).toBeNull();
    });
  });
});

describe("personPreview", () => {
  const timing = (startsLocal: string, endsLocal: string | null, zone = "Europe/Berlin") => {
    const starts = instantFromLocal(startsLocal, zone)!;
    const ends = endsLocal ? instantFromLocal(endsLocal, zone)! : null;
    return { starts_at: starts.toISOString(), ends_at: ends?.toISOString() ?? null, time_zone: zone };
  };

  it("zeigt die Zeit der Person mit Datum und ihrer Zone", () => {
    browserZone("Europe/London");
    expect(personPreview(timing("2026-12-14T19:00", "2026-12-14T21:00"))).toBe("Bei dir: Mo., 14.12., 18:00 – 20:00 Uhr (Europe/London)");
  });

  it("zeigt bei Tagwechsel beide Tage", () => {
    browserZone("Europe/London");
    expect(personPreview(timing("2026-12-15T00:30", "2026-12-15T02:00"))).toBe("Bei dir: Mo., 14.12., 23:30 Uhr – Di., 15.12., 01:00 Uhr (Europe/London)");
  });

  it("entfällt bei gleicher Zone und bei fehlender Zone des Browsers", () => {
    browserZone("Europe/Berlin");
    expect(personPreview(timing("2026-12-14T19:00", "2026-12-14T21:00"))).toBeUndefined();
    browserZone(undefined);
    expect(personPreview(timing("2026-12-14T19:00", "2026-12-14T21:00"))).toBeUndefined();
  });
});

describe("instantFromLocal", () => {
  it("rechnet Ortszeit im Winter und im Sommer", () => {
    expect(instantFromLocal("2026-12-14T19:00", "Europe/Berlin")?.toISOString()).toBe("2026-12-14T18:00:00.000Z");
    expect(instantFromLocal("2026-07-13T19:00", "Europe/Berlin")?.toISOString()).toBe("2026-07-13T17:00:00.000Z");
  });

  it("rechnet Ortszeit nach der Umstellung mit dem neuen Abstand", () => {
    expect(instantFromLocal("2026-03-29T04:00", "Europe/Berlin")?.toISOString()).toBe("2026-03-29T02:00:00.000Z");
    expect(instantFromLocal("2026-03-29T01:30", "Europe/Berlin")?.toISOString()).toBe("2026-03-29T00:30:00.000Z");
  });

  it("gibt bei unvollständiger Eingabe nichts zurück", () => {
    expect(instantFromLocal("2026-12-14", "Europe/Berlin")).toBeUndefined();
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

  it("nennt den Tag in der Zone der Person", () => {
    browserZone("Asia/Tokyo");
    expect(dateText(meeting("2026-12-14T18:00:00Z", "2026-12-14T20:00:00Z", "2026-12-14T19:00:00", "2026-12-14T21:00:00"), now)).toBe("Dienstag, 15. Dezember");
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

  it("bestimmt die Woche in der Zone der Person, nicht des Termins", () => {
    // Sonntag 23:30 UTC ist in Berlin schon Montag der nächsten Woche, in Tokio sowieso, in London noch Sonntag.
    const late = meeting("2026-12-20T23:30:00Z", "2026-12-21T00:30:00Z", "2026-12-21T00:30:00", "2026-12-21T01:30:00");
    browserZone("Europe/London");
    expect(groupAppointments([late], true, now).map((group) => group.label)).toEqual(["Diese Woche"]);
  });

  it("nimmt ohne Zone des Browsers die des Termins", () => {
    const late = meeting("2026-12-20T23:30:00Z", "2026-12-21T00:30:00Z", "2026-12-21T00:30:00", "2026-12-21T01:30:00");
    browserZone(undefined);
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

describe("nextAppointment", () => {
  const at = (id: string, status: Appointment["status"]) => ({ ...meeting(id, null, id, null), status });

  it("überspringt abgesagte Termine am Anfang", () => {
    const list = [at("a", "cancelled"), at("b", "planned"), at("c", "planned")];
    expect(nextAppointment(list)).toBe(list[1]);
  });

  it("liefert nichts, wenn alle abgesagt sind oder die Liste leer ist", () => {
    expect(nextAppointment([at("a", "cancelled")])).toBeUndefined();
    expect(nextAppointment([])).toBeUndefined();
  });
});
