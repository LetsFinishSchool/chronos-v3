import { describe, expect, it } from "vitest";
import type { ResponseSummary } from "./api";
import { groupViews } from "./summary-view";

const empty = { count: 0, people: [] };
const summary = (over: Partial<ResponseSummary>): ResponseSummary => ({ responds: true, truncated: false, accepted: empty, declined: empty, open: empty, ...over });

describe("groupViews", () => {
  it("liefert Zugesagt, Abgesagt, Offen in dieser Reihenfolge", () => {
    expect(groupViews(summary({}), "–").map((group) => group.key)).toEqual(["accepted", "declined", "open"]);
  });

  it("behält die Reihenfolge der Personen und die Zahl des Servers", () => {
    const [accepted] = groupViews(summary({ accepted: { count: 2, people: [{ id: "b", display_name: "Zoe" }, { id: "a", display_name: "Anna" }] } }), "–");
    expect(accepted!.count).toBe(2);
    expect(accepted!.people.map((person) => person.name)).toEqual(["Zoe", "Anna"]);
    expect(accepted!.more).toBe(0);
  });

  it("zählt „und N weitere“ aus count minus gelieferten Personen", () => {
    const open = groupViews(summary({ truncated: true, open: { count: 612, people: Array.from({ length: 500 }, (_, i) => ({ id: `p${i}`, display_name: `P${i}` })) } }), "–")[2]!;
    expect(open.count).toBe(612);
    expect(open.more).toBe(112);
  });

  it("setzt den Ersatztext für fehlende oder leere Namen", () => {
    const [accepted] = groupViews(summary({ accepted: { count: 2, people: [{ id: "a", display_name: null }, { id: "b", display_name: "" }] } }), "Ohne Namen");
    expect(accepted!.people.map((person) => person.name)).toEqual(["Ohne Namen", "Ohne Namen"]);
  });

  it("lässt eine leere Gruppe leer, die Zahl ist 0", () => {
    const [accepted] = groupViews(summary({}), "–");
    expect(accepted).toMatchObject({ count: 0, people: [], more: 0 });
  });
});
