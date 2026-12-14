import type { TeamEntry } from "@chronos/api";
import { describe, expect, it } from "vitest";
import { buildTree, type TeamNode } from "#lib/teams/tree";

function entry(name: string, parent: string | null, member = true): TeamEntry {
  return { id: `id-${name}`, name, parent_team_id: parent === null ? null : `id-${parent}`, member };
}

function outline(nodes: TeamNode[]): string[] {
  return nodes.flatMap((node) => [`${node.depth}:${node.team.name}`, ...outline(node.children)]);
}

describe("buildTree", () => {
  it("liefert bei leerer Liste einen leeren Baum", () => {
    expect(buildTree([])).toEqual([]);
  });

  it("verschachtelt sechs Ebenen und behält die Reihenfolge des Servers", () => {
    const teams = [
      entry("A", null),
      entry("A1", "A"),
      entry("A11", "A1"),
      entry("A111", "A11"),
      entry("A1111", "A111"),
      entry("A11111", "A1111"),
      entry("A12", "A1", false),
      entry("A2", "A", false),
      entry("B", null),
      entry("B1", "B", false),
    ];
    const roots = buildTree(teams);

    expect(roots.map((root) => root.team.name)).toEqual(["A", "B"]);
    expect(outline(roots)).toEqual(["0:A", "1:A1", "2:A11", "3:A111", "4:A1111", "5:A11111", "2:A12", "1:A2", "0:B", "1:B1"]);
    expect(roots[0]!.children.map((child) => child.team.name)).toEqual(["A1", "A2"]);
  });

  it("führt die Namen der Oberteams von der Wurzel abwärts", () => {
    const [root] = buildTree([entry("A", null), entry("A1", "A"), entry("A11", "A1")]);
    const deepest = root!.children[0]!.children[0]!;

    expect(root!.ancestors).toEqual([]);
    expect(deepest.ancestors).toEqual(["A", "A1"]);
  });

  it("macht ein Team zur Wurzel, dessen Elternteil nicht in der Liste steht", () => {
    const roots = buildTree([entry("A", null), entry("Waise", "fehlt"), entry("Waise1", "Waise")]);

    expect(outline(roots)).toEqual(["0:A", "0:Waise", "1:Waise1"]);
    expect(roots[1]!.ancestors).toEqual([]);
  });

  it("verknüpft auch, wenn das Kind vor dem Elternteil steht", () => {
    const roots = buildTree([entry("A1", "A"), entry("A", null)]);

    expect(outline(roots)).toEqual(["0:A", "1:A1"]);
  });

  it("behandelt ein Team als sein eigenes Elternteil wie eine Wurzel", () => {
    expect(outline(buildTree([entry("A", "A")]))).toEqual(["0:A"]);
  });

  it("zählt die Unter-Teams beliebiger Tiefe, auch ohne Mitgliedschaft", () => {
    const roots = buildTree([
      entry("A", null),
      entry("A1", "A"),
      entry("A11", "A1", false),
      entry("A111", "A11", false),
      entry("A2", "A", false),
      entry("B", null),
    ]);
    const counts = (nodes: TeamNode[]): string[] => nodes.flatMap((node) => [`${node.team.name}:${node.descendantCount}`, ...counts(node.children)]);

    expect(counts(roots)).toEqual(["A:4", "A1:2", "A11:1", "A111:0", "A2:0", "B:0"]);
  });

  it("zählt bei einem Team ohne Unter-Teams null", () => {
    expect(buildTree([entry("A", null)])[0]!.descendantCount).toBe(0);
  });
});
