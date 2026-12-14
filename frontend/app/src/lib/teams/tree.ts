import type { TeamEntry } from "@chronos/api";

export type TeamNode = {
  team: TeamEntry;
  depth: number;
  /** Namen der Oberteams von der Wurzel abwärts. */
  ancestors: string[];
  children: TeamNode[];
  /** Anzahl aller Unter-Teams beliebiger Tiefe, auch ohne Mitgliedschaft. */
  descendantCount: number;
};

// Ein Team, dessen Elternteil nicht in der Antwort steht (Elternteil unsichtbar oder gelöscht), gilt als Wurzel.
// Die Reihenfolge bleibt die des Servers: Wurzeln und Kinder in Listenreihenfolge.
export function buildTree(teams: readonly TeamEntry[]): TeamNode[] {
  const nodes = new Map<string, TeamNode>();
  for (const team of teams) nodes.set(team.id, { team, depth: 0, ancestors: [], children: [], descendantCount: 0 });

  const roots: TeamNode[] = [];
  for (const team of teams) {
    const node = nodes.get(team.id)!;
    const parent = team.parent_team_id === null || team.parent_team_id === team.id ? undefined : nodes.get(team.parent_team_id);
    if (parent) parent.children.push(node);
    else roots.push(node);
  }

  // Tiefe und Vorfahren erst nach dem Verknüpfen, damit die Listenreihenfolge (Eltern vor Kindern) keine Rolle spielt.
  const place = (node: TeamNode, depth: number, ancestors: string[]) => {
    node.depth = depth;
    node.ancestors = ancestors;
    for (const child of node.children) {
      place(child, depth + 1, [...ancestors, node.team.name]);
      node.descendantCount += 1 + child.descendantCount;
    }
  };
  for (const root of roots) place(root, 0, []);
  return roots;
}
