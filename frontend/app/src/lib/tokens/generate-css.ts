import { resolveColor, type TokenTree } from "./resolve.ts";

type Leaf = { $type?: string; $value?: unknown };

const SKIPPED_GROUPS = ["primitive", "breakpoint"];

function isLeaf(node: unknown): node is Leaf {
  return typeof node === "object" && node !== null && "$value" in node;
}

function leaves(node: TokenTree, path: string[]): [string[], Leaf][] {
  const out: [string[], Leaf][] = [];
  for (const [key, child] of Object.entries(node)) {
    if (key.startsWith("$") || typeof child !== "object" || child === null) continue;
    if (isLeaf(child)) out.push([[...path, key], child]);
    else out.push(...leaves(child as TokenTree, [...path, key]));
  }
  return out;
}

export function variableName(path: string[]): string {
  return `--${path.join("-")}`;
}

function shadow(tree: TokenTree, layers: Record<string, string>[]): string {
  return layers
    .map(({ offsetX, offsetY, blur, spread, color }) =>
      [offsetX, offsetY, blur, spread, resolveColor(tree, color)].join(" "),
    )
    .join(", ");
}

function gradient(tree: TokenTree, stops: { color: string; position: number }[]): string {
  const list = stops.map((s) => `${resolveColor(tree, s.color)} ${s.position * 100}%`);
  return `linear-gradient(to right, ${list.join(", ")})`;
}

function value(tree: TokenTree, leaf: Leaf): string {
  const v = leaf.$value;
  switch (leaf.$type) {
    case "color":
      return resolveColor(tree, v as string);
    case "shadow":
      return shadow(tree, v as Record<string, string>[]);
    case "gradient":
      return gradient(tree, v as { color: string; position: number }[]);
    case "fontFamily":
      return (v as string[]).map((f) => (/\s/.test(f) ? `"${f}"` : f)).join(", ");
    default:
      return String(v);
  }
}

/** Je Typografiestil eine Variable pro Eigenschaft, z. B. `--typography-heading-h1-font-size`. */
function typographyDeclarations(path: string[], leaf: Leaf): [string, string][] {
  const props: Record<string, string> = {
    fontSize: "font-size",
    fontWeight: "font-weight",
    lineHeight: "line-height",
  };
  return Object.entries(leaf.$value as Record<string, string | number>)
    .filter(([key]) => key in props)
    .map(([key, v]) => [variableName([...path, props[key]]), String(v)]);
}

function declarations(tree: TokenTree, group: TokenTree, prefix: string[]): [string, string][] {
  return leaves(group, prefix).flatMap(([path, leaf]) =>
    leaf.$type === "typography"
      ? typographyDeclarations(path, leaf)
      : [[variableName(path), value(tree, leaf)] as [string, string]],
  );
}

function block(selector: string, decls: [string, string][], indent: string): string {
  const lines = decls.map(([name, v]) => `${indent}  ${name}: ${v};`);
  return [`${indent}${selector} {`, ...lines, `${indent}}`].join("\n");
}

/** Erzeugt den Inhalt von `tokens.css` aus dem Token-Baum (DTCG). */
export function generateCss(tree: TokenTree): string {
  const semantic = tree["semantic"] as TokenTree;
  const shared = Object.keys(tree).filter(
    (key) => !key.startsWith("$") && key !== "semantic" && !SKIPPED_GROUPS.includes(key),
  );
  const sharedDecls = shared.flatMap((key) => declarations(tree, tree[key] as TokenTree, [key]));
  // `typography.style.<name>` wird zu `typography-<name>`, ohne das Wort `style`.
  const sharedNamed = sharedDecls.map(([n, v]): [string, string] => [
    n.replace("--typography-style-", "--typography-"),
    v,
  ]);
  const light = declarations(tree, semantic["light"] as TokenTree, []);
  const dark = declarations(tree, semantic["dark"] as TokenTree, []);
  return [
    "/* Erzeugt von `npm run tokens:css` aus designs/tokens/tokens.json. Nicht von Hand ändern. */",
    block(":root", [["color-scheme", "light dark"], ...light, ...sharedNamed], ""),
    "",
    "@media (prefers-color-scheme: dark) {",
    block(":root", dark, "  "),
    "}",
    "",
  ].join("\n");
}
