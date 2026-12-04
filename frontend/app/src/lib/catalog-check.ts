import { parse, Visitor, type Message, type VariableReference } from "@fluent/syntax";

// Nur für Tests und Skripte: @fluent/syntax ist eine Entwicklungsabhängigkeit und gehört nicht ins Bundle.

class VariableCollector extends Visitor {
  readonly names = new Set<string>();

  visitVariableReference(node: VariableReference): void {
    this.names.add(node.id.name);
  }
}

function variablesOf(entry: Message): Set<string> {
  const collector = new VariableCollector();
  collector.visit(entry);
  return collector.names;
}

export function describeCatalog(source: string): Map<string, Set<string>> {
  const resource = parse(source, { withSpans: false });
  const junk = resource.body.filter((entry) => entry.type === "Junk");
  if (junk.length > 0) throw new Error(`Syntaxfehler: ${junk.map((entry) => entry.content.trim()).join(" | ")}`);
  const messages = new Map<string, Set<string>>();
  for (const entry of resource.body) {
    if (entry.type !== "Message") continue;
    messages.set(entry.id.name, variablesOf(entry));
  }
  return messages;
}

export function compareCatalogs(sources: Record<string, string>, base: string): string[] {
  const problems: string[] = [];
  const reference = describeCatalog(sources[base]);
  for (const [tag, source] of Object.entries(sources)) {
    if (tag === base) continue;
    const messages = describeCatalog(source);
    for (const [key, variables] of reference) {
      const other = messages.get(key);
      if (!other) {
        problems.push(`${tag}: Nachricht ${key} fehlt`);
        continue;
      }
      if ([...variables].sort().join() !== [...other].sort().join()) {
        problems.push(`${tag}: ${key} hat andere Variablen (${[...other].sort().join(", ")}) als ${base} (${[...variables].sort().join(", ")})`);
      }
    }
    for (const key of messages.keys()) if (!reference.has(key)) problems.push(`${tag}: Nachricht ${key} gibt es in ${base} nicht`);
  }
  return problems;
}
