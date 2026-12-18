import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { TeamEntry } from "@chronos/api";
import { changesOf, firstError, formError, teamOptions, validate, valuesFromAppointment, zonePreview, type FormValues } from "#lib/appointments/form";
import { setLanguage } from "#lib/i18n";

const valid: FormValues = {
  kind: "ranged",
  title: "Leiterrunde",
  teamId: "t1",
  startDate: "2026-12-14",
  startTime: "19:00",
  endDate: "2026-12-14",
  endTime: "21:00",
  location: "",
  description: "",
};

describe("validate", () => {
  it("lässt ein vollständiges Formular durch", () => {
    expect(validate(valid)).toEqual({});
  });

  it("verlangt Titel, Team, Beginn und bei „Mit Ende“ das Ende", () => {
    const errors = validate({ ...valid, title: "   ", teamId: "", startTime: "", endDate: "" });
    expect(errors).toEqual({ title: "required", team: "required", start: "required", end: "required" });
  });

  it("prüft bei „Nur Zeitpunkt“ kein Ende, auch nicht das gemerkte", () => {
    expect(validate({ ...valid, kind: "point", endDate: "", endTime: "" })).toEqual({});
    expect(validate({ ...valid, kind: "point", endDate: "2020-01-01" })).toEqual({});
  });

  it("zählt Unicode-Zeichen: 100 Zeichen gelten, 101 nicht", () => {
    expect(validate({ ...valid, title: "😀".repeat(100) }).title).toBeUndefined();
    expect(validate({ ...valid, title: "😀".repeat(101) }).title).toBe("too-long");
    expect(validate({ ...valid, title: `  ${"a".repeat(100)}  ` }).title).toBeUndefined();
  });

  it("begrenzt Ort auf 100 und Beschreibung auf 2000 Zeichen", () => {
    expect(validate({ ...valid, location: "o".repeat(101) }).location).toBe("too-long");
    expect(validate({ ...valid, location: "o".repeat(100) }).location).toBeUndefined();
    expect(validate({ ...valid, description: "d".repeat(2001) }).description).toBe("too-long");
    expect(validate({ ...valid, description: "d".repeat(2000) }).description).toBeUndefined();
  });

  it("verlangt ein Ende nach dem Beginn, auch über Mitternacht", () => {
    expect(validate({ ...valid, endTime: "19:00" }).end).toBe("not-after-start");
    expect(validate({ ...valid, endTime: "18:00" }).end).toBe("not-after-start");
    expect(validate({ ...valid, startTime: "23:00", endDate: "2026-12-15", endTime: "01:00" })).toEqual({});
  });
});

describe("firstError", () => {
  it("liefert das erste Feld in Dialogreihenfolge", () => {
    expect(firstError({ end: "required", team: "required" })).toBe("team");
    expect(firstError({})).toBeUndefined();
  });
});

function team(id: string, name: string, parent: string | null, member: boolean): TeamEntry {
  return { id, name, parent_team_id: parent, member } as TeamEntry;
}

describe("teamOptions", () => {
  it("zeigt nur Teams mit Mitgliedschaft, Unter-Teams mit Pfad", () => {
    const options = teamOptions([
      team("a", "Jugendkreis", null, true),
      team("b", "Lagerleitung", "a", true),
      team("c", "Fremd", null, false),
      team("d", "Technik", null, true),
      team("e", "Geheim", "c", false),
    ]);
    expect(options).toEqual([
      { value: "a", label: "Jugendkreis" },
      { value: "b", label: "Jugendkreis › Lagerleitung" },
      { value: "d", label: "Technik" },
    ]);
  });

  it("nennt den Pfad auch über ein Oberteam ohne Mitgliedschaft", () => {
    expect(teamOptions([team("c", "Fremd", null, false), team("e", "Lager", "c", true)])).toEqual([{ value: "e", label: "Fremd › Lager" }]);
  });
});

describe("valuesFromAppointment", () => {
  const detail = {
    id: "a1",
    team_id: "t1",
    team_name: "Technik",
    title: "Leiterrunde",
    description: "Text",
    location: "Haus",
    kind: "meeting",
    status: "planned",
    starts_at: "2026-12-14T18:00:00Z",
    ends_at: "2026-12-14T20:00:00Z",
    starts_local: "2026-12-14T19:00:00",
    ends_local: "2026-12-14T21:00:00",
    time_zone: "Europe/Berlin",
  } as Parameters<typeof valuesFromAppointment>[0];

  it("belegt das Formular aus den Ortszeiten vor, ohne Sekunden", () => {
    expect(valuesFromAppointment(detail)).toEqual({
      kind: "ranged",
      title: "Leiterrunde",
      teamId: "t1",
      startDate: "2026-12-14",
      startTime: "19:00",
      endDate: "2026-12-14",
      endTime: "21:00",
      location: "Haus",
      description: "Text",
    });
  });

  it("lässt bei „Nur Zeitpunkt“ das Ende leer", () => {
    const values = valuesFromAppointment({ ...detail, kind: "deadline", ends_local: null });
    expect(values.kind).toBe("point");
    expect(values.endDate).toBe("");
    expect(values.endTime).toBe("");
  });

  it("behält Sekunden, die nicht null sind, damit nichts unbemerkt abgeschnitten wird", () => {
    expect(valuesFromAppointment({ ...detail, starts_local: "2026-12-14T19:00:30" }).startTime).toBe("19:00:30");
  });
});

describe("changesOf", () => {
  it("ist leer, wenn sich nichts geändert hat", () => {
    expect(changesOf(valid, { ...valid })).toEqual({});
  });

  it("meldet Titel und Ort, Leerraum am Rand zählt nicht", () => {
    expect(changesOf(valid, { ...valid, title: " Leiterrunde ", location: "Haus" })).toEqual({ location: "Haus" });
    expect(changesOf(valid, { ...valid, title: "Neu" })).toEqual({ title: "Neu" });
  });

  it("meldet einen geleerten Ort", () => {
    expect(changesOf({ ...valid, location: "Haus" }, valid)).toEqual({ location: "" });
  });

  it("meldet Verschieben als Beginn und Ende", () => {
    expect(changesOf(valid, { ...valid, startDate: "2026-12-21", endDate: "2026-12-21" })).toEqual({
      startsLocal: "2026-12-21T19:00",
      endsLocal: "2026-12-21T21:00",
    });
  });

  it("sendet bei „Nur Zeitpunkt“ nie ein Ende", () => {
    const point: FormValues = { ...valid, kind: "point", endDate: "", endTime: "" };
    expect(changesOf(point, { ...point, startTime: "20:00", endDate: "2030-01-01", endTime: "10:00" })).toEqual({ startsLocal: "2026-12-14T20:00" });
  });
});

describe("formError", () => {
  it("ordnet die Felder des Servers denen des Formulars zu", () => {
    expect(formError("starts", "invalid")).toEqual({ field: "start", error: "required" });
    expect(formError("ends", "not-after-start")).toEqual({ field: "end", error: "not-after-start" });
    expect(formError("title", "too-long")).toEqual({ field: "title", error: "too-long" });
  });
});

describe("zonePreview", () => {
  const values = { kind: "ranged" as const, title: "", teamId: "", startDate: "2026-12-14", startTime: "19:00", endDate: "2026-12-14", endTime: "21:00", location: "", description: "" };
  const resolvedOptions = Intl.DateTimeFormat.prototype.resolvedOptions;
  const browserZone = (timeZone: string) =>
    vi.spyOn(Intl.DateTimeFormat.prototype, "resolvedOptions").mockImplementation(function (this: Intl.DateTimeFormat) {
      return { ...resolvedOptions.call(this), timeZone };
    });

  beforeEach(() => setLanguage("de"));
  afterEach(() => vi.restoreAllMocks());

  it("rechnet die Eingabe in die Zone der Person um", () => {
    browserZone("Europe/London");
    expect(zonePreview(values, "Europe/Berlin")).toBe("Bei dir: Mo., 14.12., 18:00 – 20:00 Uhr (Europe/London)");
  });

  it("rechnet eine Frist als Zeitpunkt", () => {
    browserZone("Europe/London");
    expect(zonePreview({ ...values, kind: "point" }, "Europe/Berlin")).toBe("Bei dir: Mo., 14.12., 18:00 Uhr (Europe/London)");
  });

  it("zeigt nichts bei gleicher Zone, unvollständiger Eingabe oder Ende vor dem Beginn", () => {
    browserZone("Europe/Berlin");
    expect(zonePreview(values, "Europe/Berlin")).toBeUndefined();
    browserZone("Europe/London");
    expect(zonePreview({ ...values, startTime: "" }, "Europe/Berlin")).toBeUndefined();
    expect(zonePreview({ ...values, endTime: "" }, "Europe/Berlin")).toBeUndefined();
    expect(zonePreview({ ...values, endTime: "18:00" }, "Europe/Berlin")).toBeUndefined();
  });
});
