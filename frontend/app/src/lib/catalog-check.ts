import { parse, type Pattern, type SelectExpression } from "@fluent/syntax";

// Nur für Tests und Skripte: @fluent/syntax ist eine Entwicklungsabhängigkeit und gehört nicht ins Bundle.

function collectVariables(pattern: Pattern, into: Set<string>): void {
  for (const element of pattern.elements) {
    if (element.type !== "Placeable") continue;
    const expression = element.expression;
    if (expression.type === "VariableReference") into.add(expression.id.name);
    if (expression.type === "SelectExpression") collectSelect(expression, into);
  }
}

function collectSelect(select: SelectExpression, into: Set<string>): void {
  if (select.selector.type === "VariableReference") into.add(select.selector.id.name);
  for (const variant of select.variants) collectVariables(variant.value, into);
}

/** Nachrichtenkennung → Variablennamen; wirft bei Syntaxfehlern (Junk). */
export function describeCatalog(source: string): Map<string, Set<string>> {
  const resource = parse(source, { withSpans: false });
  const junk = resource.body.filter((entry) => entry.type === "Junk");
  if (junk.length > 0) throw new Error(`Syntaxfehler: ${junk.map((entry) => entry.content.trim()).join(" | ")}`);
  const messages = new Map<string, Set<string>>();
  for (const entry of resource.body) {
    if (entry.type !== "Message") continue;
    const variables = new Set<string>();
    if (entry.value) collectVariables(entry.value, variables);
    for (const attribute of entry.attributes) collectVariables(attribute.value, variables);
    messages.set(entry.id.name, variables);
  }
  return messages;
}

/** Abweichungen jeder Sprache von der Bezugssprache als lesbare Meldungen. */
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
