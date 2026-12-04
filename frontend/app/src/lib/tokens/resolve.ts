export type TokenTree = { [key: string]: TokenTree | string | number | unknown };

export type Rgb = readonly [number, number, number];

const ALIAS = /^\{([^{}]+)\}$/;
const HEX = /^#([0-9a-fA-F]{6})$/;

function lookup(tree: TokenTree, path: string): unknown {
  let node: unknown = tree;
  for (const part of path.split(".")) {
    if (typeof node !== "object" || node === null || !(part in node)) {
      throw new Error(`Token not found: ${path}`);
    }
    node = (node as TokenTree)[part];
  }
  return node;
}

/** Löst `{a.b.c}` rekursiv zu einem Hex-Wert auf; Hex-Werte bleiben unverändert. */
export function resolveColor(tree: TokenTree, value: string, seen: string[] = []): string {
  const alias = ALIAS.exec(value);
  if (!alias) return value;
  const path = alias[1];
  if (seen.includes(path)) {
    throw new Error(`Alias cycle: ${[...seen, path].join(" -> ")}`);
  }
  const node = lookup(tree, path);
  const next = (node as TokenTree | null)?.["$value"];
  if (typeof next !== "string") {
    throw new Error(`Token has no color value: ${path}`);
  }
  return resolveColor(tree, next, [...seen, path]);
}

export function parseHex(hex: string): Rgb {
  const match = HEX.exec(hex);
  if (!match) throw new Error(`Not a #RRGGBB color: ${hex}`);
  const n = parseInt(match[1], 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

/** Löst den Token unter `path` zu RGB auf. */
export function resolveRgb(tree: TokenTree, path: string): Rgb {
  const node = lookup(tree, path) as TokenTree;
  const value = node["$value"];
  if (typeof value !== "string") throw new Error(`Token has no color value: ${path}`);
  return parseHex(resolveColor(tree, value, [path]));
}

/** Pfade aller Farb-Tokens (Blätter mit `$type: color`) direkt unter `path`, rekursiv. */
export function colorTokenPaths(tree: TokenTree, path: string): string[] {
  const out: string[] = [];
  const walk = (node: TokenTree, prefix: string) => {
    for (const [key, child] of Object.entries(node)) {
      if (key.startsWith("$") || typeof child !== "object" || child === null) continue;
      const childPath = `${prefix}.${key}`;
      if ((child as TokenTree)["$type"] === "color") out.push(childPath);
      else walk(child as TokenTree, childPath);
    }
  };
  walk(lookup(tree, path) as TokenTree, path);
  return out;
}
