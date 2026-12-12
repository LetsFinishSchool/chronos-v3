// Erzeugt je Richtung die CSS-Variablen und die Kontrastwerte aus designs/tokens/tokens.json plus richtung-*/tokens.json.
//
//   node designs/entwurf/tools/tokens.mjs          schreibt tokens.css, $extensions in tokens.json und die Tabellen in token-vorschlag.md
//   node designs/entwurf/tools/tokens.mjs --check  schreibt nichts, scheitert bei Unterschreitung oder veralteten Dateien
//
// Die Kontrastregeln folgen frontend/app/src/lib/tokens/contrast.test.ts; was für neue Tokens dazukommt, steht in EXTRA_RULES.

import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const ENTWURF = join(dirname(fileURLToPath(import.meta.url)), "..");
const BASE = join(ENTWURF, "..", "tokens", "tokens.json");
const DIRECTIONS = ["richtung-a", "richtung-b"];
const MODES = ["light", "dark"];
const TEXT_LIMIT = 4.5;
const NON_TEXT_LIMIT = 3;
const TIGHT_MARGIN = 0.15;

// Text auf eigenen Flächen: steht nur auf seiner Partnerfläche, nie auf beliebigem bg.*.
const ON_TOKENS = ["text.on-brand", "text.on-accent", "text.on-inverse", "text.on-staging"];
// Flächen, auf denen nur ihr Partnertext steht.
const OWN_SURFACES = ["bg.danger", "bg.accent", "bg.inverse", "bg.staging"];

const ICON_COLORS = ["text.primary", "text.secondary", "text.brand", "text.info", "text.success", "text.warning", "text.danger"];

const BASE_RULES = [
  { name: "text on backgrounds", limit: TEXT_LIMIT, foreground: ["text.*", ...ON_TOKENS.map((t) => `!${t}`)], background: ["bg.*", ...OWN_SURFACES.map((t) => `!${t}`)] },
  { name: "text on brand", limit: TEXT_LIMIT, foreground: ["text.on-brand"], background: ["brand.primary", "bg.danger"] },
  {
    name: "non-text on surface and page",
    limit: NON_TEXT_LIMIT,
    foreground: ["brand.primary", "bg.danger", "status.*", "focus.ring", "border.control", "border.brand", "border.success", "border.danger"],
    background: ["bg.surface", "bg.page"],
  },
  { name: "icons on backgrounds", limit: NON_TEXT_LIMIT, foreground: ICON_COLORS, background: ["bg.*", ...OWN_SURFACES.map((t) => `!${t}`)] },
  { name: "focus ring and control border on muted and brand-subtle", limit: NON_TEXT_LIMIT, foreground: ["focus.ring", "border.control"], background: ["bg.muted", "bg.brand-subtle"] },
];

// Nur angewandt, wenn die Richtung die Tokens hat.
const EXTRA_RULES = [
  { name: "text on accent", limit: TEXT_LIMIT, foreground: ["text.on-accent"], background: ["bg.accent"] },
  { name: "text on inverse", limit: TEXT_LIMIT, foreground: ["text.on-inverse"], background: ["bg.inverse"] },
  { name: "text on staging", limit: TEXT_LIMIT, foreground: ["text.on-staging"], background: ["bg.staging"] },
  { name: "indicator and focus on inverse", limit: NON_TEXT_LIMIT, foreground: ["bg.accent", "focus.on-inverse"], background: ["bg.inverse"] },
  { name: "navigation indicator on surface and page", limit: NON_TEXT_LIMIT, foreground: ["border.nav-active"], background: ["bg.surface", "bg.page", "bg.brand-subtle"] },
];

const EXCEPTIONS = ["border.default"];
const GRADIENTS_WITH_TEXT = [
  { token: "gradient.brand", foreground: "primitive.white", limit: TEXT_LIMIT },
  { token: "gradient.landing", foreground: "primitive.white", limit: TEXT_LIMIT },
];

const readJson = (path) => JSON.parse(readFileSync(path, "utf8"));
const isObject = (v) => typeof v === "object" && v !== null && !Array.isArray(v);
const isLeaf = (v) => isObject(v) && "$value" in v;

function merge(base, overlay) {
  const out = structuredClone(base);
  for (const [key, value] of Object.entries(overlay)) {
    if (key === "$extensions" || key === "$description") continue;
    out[key] = isObject(value) && !isLeaf(value) && isObject(out[key]) ? merge(out[key], value) : structuredClone(value);
  }
  return out;
}

function lookup(tree, path) {
  return path.split(".").reduce((node, part) => {
    if (!isObject(node) || !(part in node)) throw new Error(`Token not found: ${path}`);
    return node[part];
  }, tree);
}

function resolveColor(tree, value, seen = []) {
  const alias = /^\{([^{}]+)\}$/.exec(value);
  if (!alias) return value;
  if (seen.includes(alias[1])) throw new Error(`Alias cycle: ${[...seen, alias[1]].join(" -> ")}`);
  return resolveColor(tree, lookup(tree, alias[1]).$value, [...seen, alias[1]]);
}

function rgb(hex) {
  const m = /^#([0-9a-fA-F]{6})$/.exec(hex);
  if (!m) throw new Error(`Not a #RRGGBB color: ${hex}`);
  const n = parseInt(m[1], 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

const channel = (c) => (c / 255 <= 0.04045 ? c / 255 / 12.92 : ((c / 255 + 0.055) / 1.055) ** 2.4);
const luminance = ([r, g, b]) => 0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b);
function contrast(a, b) {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
}

function colorPaths(node, prefix = "") {
  return Object.entries(node).flatMap(([key, child]) => {
    if (key.startsWith("$") || !isObject(child)) return [];
    const path = prefix ? `${prefix}.${key}` : key;
    if (child.$type === "color") return [path];
    return colorPaths(child, path);
  });
}

function select(all, selectors) {
  const included = new Set();
  for (const s of selectors.filter((s) => !s.startsWith("!"))) {
    const matches = s.endsWith(".*") ? all.filter((t) => t.startsWith(s.slice(0, -1))) : all.filter((t) => t === s);
    matches.forEach((t) => included.add(t));
  }
  selectors.filter((s) => s.startsWith("!")).forEach((s) => included.delete(s.slice(1)));
  return [...included];
}

function measure(tree) {
  const rows = [];
  const covered = Object.fromEntries(MODES.map((m) => [m, new Set()]));
  for (const mode of MODES) {
    const all = colorPaths(tree.semantic[mode]);
    const color = (t) => rgb(resolveColor(tree, lookup(tree, `semantic.${mode}.${t}`).$value));
    for (const rule of [...BASE_RULES, ...EXTRA_RULES]) {
      const fg = select(all, rule.foreground);
      const bg = select(all, rule.background);
      if (fg.length === 0 || bg.length === 0) {
        if (BASE_RULES.includes(rule)) throw new Error(`Rule ${rule.name} matches nothing in ${mode}`);
        continue;
      }
      for (const f of fg) {
        for (const b of bg) {
          covered[mode].add(f).add(b);
          const ratio = contrast(color(f), color(b));
          rows.push({ mode, rule: rule.name, foreground: f, background: b, ratio, limit: rule.limit });
        }
      }
    }
    const unchecked = all.filter((t) => !covered[mode].has(t) && !EXCEPTIONS.includes(t));
    if (unchecked.length) throw new Error(`Tokens without a contrast rule in ${mode}: ${unchecked.join(", ")}`);
  }
  for (const g of GRADIENTS_WITH_TEXT) {
    const stops = lookup(tree, g.token).$value.map((s) => ({ color: rgb(resolveColor(tree, s.color)), position: s.position }));
    const fg = rgb(resolveColor(tree, lookup(tree, g.foreground).$value));
    let worst = Infinity;
    for (let p = 0; p <= 100; p += 1) {
      const after = stops.findIndex((s) => s.position >= p / 100);
      let c;
      if (after <= 0) c = stops[Math.max(after, 0)].color;
      else {
        const [from, to] = [stops[after - 1], stops[after]];
        const t = (p / 100 - from.position) / (to.position - from.position);
        c = from.color.map((v, i) => v + (to.color[i] - v) * t);
      }
      worst = Math.min(worst, contrast(fg, c));
    }
    rows.push({ mode: "beide", rule: "gradient with white text", foreground: g.foreground, background: g.token, ratio: worst, limit: g.limit });
  }
  return rows;
}

// CSS-Namen wie frontend/app/src/lib/tokens/generate-css.ts; dazu font-family und letter-spacing der Textstile.
function variableName(path) {
  const named = path[0] === "typography" && path[1] === "style" ? [path[0], ...path.slice(2)] : path;
  return `--${named.join("-")}`;
}

function cssValue(tree, leaf) {
  const v = leaf.$value;
  switch (leaf.$type) {
    case "color":
      return resolveColor(tree, v);
    case "shadow":
      return v.map((l) => [l.offsetX, l.offsetY, l.blur, l.spread, resolveColor(tree, l.color)].join(" ")).join(", ");
    case "gradient":
      return `linear-gradient(to right, ${v.map((s) => `${resolveColor(tree, s.color)} ${s.position * 100}%`).join(", ")})`;
    case "fontFamily":
      return [...v, "system-ui", "sans-serif"].map((f) => (/\s/.test(f) ? `"${f}"` : f)).join(", ");
    case "cubicBezier":
      return `cubic-bezier(${v.join(", ")})`;
    default:
      return String(v);
  }
}

const TYPO_PROPS = { fontFamily: "font-family", fontSize: "font-size", fontWeight: "font-weight", lineHeight: "line-height", letterSpacing: "letter-spacing" };

function declarations(tree, node, path) {
  return Object.entries(node).flatMap(([key, child]) => {
    if (key.startsWith("$") || !isObject(child)) return [];
    const p = [...path, key];
    if (!isLeaf(child)) return declarations(tree, child, p);
    if (child.$type === "typography") {
      return Object.entries(child.$value)
        .filter(([k]) => k in TYPO_PROPS)
        .map(([k, v]) => [variableName([...p, TYPO_PROPS[k]]), k === "fontFamily" ? cssValue(tree, { $type: "fontFamily", $value: [v] }) : String(v)]);
    }
    return [[variableName(p), cssValue(tree, child)]];
  });
}

function css(tree, direction) {
  const shared = Object.keys(tree).filter((k) => !k.startsWith("$") && !["semantic", "primitive", "breakpoint"].includes(k));
  const block = (sel, decls, indent) => [`${indent}${sel} {`, ...decls.map(([n, v]) => `${indent}  ${n}: ${v};`), `${indent}}`].join("\n");
  return [
    `/* Erzeugt von designs/entwurf/tools/tokens.mjs aus designs/tokens/tokens.json und ${direction}/tokens.json. Nicht von Hand ändern. */`,
    block(":root", [["color-scheme", "light dark"], ...declarations(tree, tree.semantic.light, []), ...shared.flatMap((k) => declarations(tree, tree[k], [k]))], ""),
    "",
    "@media (prefers-color-scheme: dark) {",
    block(":root", declarations(tree, tree.semantic.dark, []), "  "),
    "}",
    "",
  ].join("\n");
}

const fmt = (r) => r.toFixed(2).replace(".", ",");

function table(rows) {
  const lines = ["| Modus | Regel | Vordergrund | Hintergrund | Kontrast | Grenze | Ergebnis |", "|---|---|---|---|---|---|---|"];
  for (const r of rows) {
    const verdict = r.ratio < r.limit ? "**verfehlt**" : r.ratio < r.limit + TIGHT_MARGIN ? "knapp" : "ok";
    lines.push(`| ${r.mode} | ${r.rule} | \`${r.foreground}\` | \`${r.background}\` | ${fmt(r.ratio)} : 1 | ${fmt(r.limit)} : 1 | ${verdict} |`);
  }
  return lines.join("\n");
}

function extension(rows) {
  const out = {};
  for (const r of rows) {
    out[r.mode] ??= {};
    out[r.mode][`${r.foreground} auf ${r.background}`] = Math.round(r.ratio * 100) / 100;
  }
  return out;
}

function replaceBetween(text, marker, content) {
  const start = `<!-- ${marker}:start -->`;
  const end = `<!-- ${marker}:end -->`;
  const a = text.indexOf(start);
  const b = text.indexOf(end);
  if (a < 0 || b < a) throw new Error(`Marker ${marker} missing in token-vorschlag.md`);
  return `${text.slice(0, a + start.length)}\n${content}\n${text.slice(b)}`;
}

const check = process.argv.includes("--check");
const base = readJson(BASE);
let failures = 0;
let stale = [];
const vorschlagPath = join(ENTWURF, "token-vorschlag.md");
let vorschlag = readFileSync(vorschlagPath, "utf8");

for (const direction of DIRECTIONS) {
  const overlayPath = join(ENTWURF, direction, "tokens.json");
  const overlay = readJson(overlayPath);
  const tree = merge(base, overlay);
  const rows = measure(tree);
  const failed = rows.filter((r) => r.ratio < r.limit);
  failures += failed.length;
  for (const f of failed) console.error(`FAIL ${direction} ${f.mode}: ${f.foreground} on ${f.background} ${fmt(f.ratio)} < ${f.limit}`);
  const minText = Math.min(...rows.filter((r) => r.limit === TEXT_LIMIT).map((r) => r.ratio));
  const minNonText = Math.min(...rows.filter((r) => r.limit === NON_TEXT_LIMIT).map((r) => r.ratio));
  console.log(`${direction}: ${rows.length} Paare, kleinster Textwert ${fmt(minText)}, kleinster Nicht-Text-Wert ${fmt(minNonText)}, ${failed.length} Unterschreitungen`);

  const outputs = [
    [join(ENTWURF, direction, "tokens", "tokens.css"), css(tree, direction)],
    [overlayPath, `${JSON.stringify({ ...overlay, $extensions: { "chronos.kontrast": extension(rows) } }, null, 2)}\n`],
  ];
  vorschlag = replaceBetween(vorschlag, `kontrast-${direction}`, table(rows));
  for (const [path, content] of outputs) {
    let current = "";
    try {
      current = readFileSync(path, "utf8");
    } catch {}
    if (current === content) continue;
    if (check) stale.push(path);
    else {
      mkdirSync(dirname(path), { recursive: true });
      writeFileSync(path, content);
    }
  }
}

if (vorschlag !== readFileSync(vorschlagPath, "utf8")) {
  if (check) stale.push(vorschlagPath);
  else writeFileSync(vorschlagPath, vorschlag);
}

if (stale.length) console.error(`Veraltet, bitte ohne --check ausführen: ${stale.join(", ")}`);
if (failures || stale.length) process.exit(1);
