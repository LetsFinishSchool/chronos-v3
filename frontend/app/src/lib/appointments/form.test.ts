import { describe, expect, it } from "vitest";
import type { TeamEntry } from "@chronos/api";
import { firstError, teamOptions, validate, type FormValues } from "#lib/appointments/form";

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
