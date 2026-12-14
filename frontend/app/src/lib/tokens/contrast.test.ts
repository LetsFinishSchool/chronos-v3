import { describe, expect, it } from "vitest";
import tokensJson from "../../../../../designs/tokens/tokens.json";
import { colorTokenPaths, parseHex, resolveColor, resolveRgb, type Rgb, type TokenTree } from "./resolve";

const tokens: TokenTree = tokensJson;

const MODES = ["light", "dark"] as const;
type Mode = (typeof MODES)[number];

const TEXT_LIMIT = 4.5;
const NON_TEXT_LIMIT = 3;
// Pairs within this distance of their limit are reported as "tight".
const TIGHT_MARGIN = 0.15;

// Selectors are token paths below `semantic.<mode>`; `group.*` matches every token of a group.
type Rule = { name: string; limit: number; foreground: string[]; background: string[] };

// Texts and surfaces that belong together: the text only stands on its partner surface, never on an arbitrary bg.*.
const ON_TEXT_TOKENS = ["text.on-brand", "text.on-accent", "text.on-staging"];
const OWN_SURFACES = ["bg.danger", "bg.accent", "bg.staging"];

const TEXT_TOKENS = ["text.*", ...ON_TEXT_TOKENS.map((t) => `!${t}`)];
const ALL_BACKGROUNDS = ["bg.*", ...OWN_SURFACES.map((t) => `!${t}`)];

// Icons inherit the text color (currentColor), so only these text tokens may color them (K-012, icon rules).
// text.muted is left out: it marks disabled controls, which are exempt from contrast.
// The 3 : 1 rule is looser than "text on backgrounds" (4.5 : 1) and only pins the allowed list.
const ICON_COLORS = [
  "text.primary",
  "text.secondary",
  "text.brand",
  "text.info",
  "text.success",
  "text.warning",
  "text.danger",
];

const RULES: Rule[] = [
  {
    name: "text on backgrounds",
    limit: TEXT_LIMIT,
    foreground: TEXT_TOKENS,
    background: ALL_BACKGROUNDS,
  },
  { name: "text on brand", limit: TEXT_LIMIT, foreground: ["text.on-brand"], background: ["brand.primary", "bg.danger"] },
  { name: "text on accent", limit: TEXT_LIMIT, foreground: ["text.on-accent"], background: ["bg.accent"] },
  { name: "text on staging", limit: TEXT_LIMIT, foreground: ["text.on-staging"], background: ["bg.staging"] },
  {
    name: "non-text on surface and page",
    limit: NON_TEXT_LIMIT,
    foreground: [
      "brand.primary",
      "bg.danger",
      "status.*",
      "focus.ring",
      "border.control",
      "border.brand",
      "border.success",
      "border.danger",
    ],
    background: ["bg.surface", "bg.page"],
  },
  {
    name: "icons on backgrounds",
    limit: NON_TEXT_LIMIT,
    foreground: ICON_COLORS,
    background: ALL_BACKGROUNDS,
  },
  {
    name: "navigation indicator on surface, page and brand-subtle",
    limit: NON_TEXT_LIMIT,
    foreground: ["border.nav-active"],
    background: ["bg.surface", "bg.page", "bg.brand-subtle"],
  },
  {
    name: "focus ring and control border on muted and brand-subtle",
    limit: NON_TEXT_LIMIT,
    foreground: ["focus.ring", "border.control"],
    background: ["bg.muted", "bg.brand-subtle"],
  },
];

// Not checked on purpose:
// - border.default is purely decorative (K-012), it never carries information.
// - dark brand.primary on bg.muted is not an allowed use, so no rule pairs them.
const EXCEPTIONS = ["border.default"];

const GRADIENTS = [
  { token: "gradient.brand", foreground: "primitive.white", limit: TEXT_LIMIT },
  { token: "gradient.landing", foreground: "primitive.white", limit: TEXT_LIMIT },
];

type Measurement = {
  mode: Mode | "any";
  foreground: string;
  background: string;
  ratio: number;
  limit: number;
  tight: boolean;
};

function channel(c: number): number {
  const s = c / 255;
  return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
}

function luminance([r, g, b]: Rgb): number {
  return 0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b);
}

function contrast(a: Rgb, b: Rgb): number {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
}

function tokensOf(mode: Mode): string[] {
  const base = `semantic.${mode}`;
  return colorTokenPaths(tokens, base).map((path) => path.slice(base.length + 1));
}

function select(mode: Mode, selectors: string[]): string[] {
  const all = tokensOf(mode);
  const included = new Set<string>();
  for (const selector of selectors.filter((s) => !s.startsWith("!"))) {
    const matches = selector.endsWith(".*")
      ? all.filter((token) => token.startsWith(selector.slice(0, -1)))
      : all.filter((token) => token === selector);
    if (matches.length === 0) throw new Error(`Selector matches no token in ${mode}: ${selector}`);
    matches.forEach((token) => included.add(token));
  }
  for (const selector of selectors.filter((s) => s.startsWith("!"))) {
    included.delete(selector.slice(1));
  }
  return [...included];
}

function measure(mode: Mode, rule: Rule): Measurement[] {
  const rgb = (token: string) => resolveRgb(tokens, `semantic.${mode}.${token}`);
  return select(mode, rule.foreground).flatMap((fg) =>
    select(mode, rule.background).map((bg) => {
      const ratio = contrast(rgb(fg), rgb(bg));
      return {
        mode,
        foreground: fg,
        background: bg,
        ratio,
        limit: rule.limit,
        tight: ratio >= rule.limit && ratio < rule.limit + TIGHT_MARGIN,
      };
    }),
  );
}

type Stop = { color: string; position: number };

function gradientStops(token: string): { color: Rgb; position: number }[] {
  const node = token.split(".").reduce<TokenTree>((n, part) => n[part] as TokenTree, tokens);
  return (node["$value"] as Stop[]).map((stop) => ({
    color: parseHex(resolveColor(tokens, stop.color)),
    position: stop.position,
  }));
}

function colorAt(stops: { color: Rgb; position: number }[], position: number): Rgb {
  const after = stops.findIndex((stop) => stop.position >= position);
  if (after <= 0) return stops[Math.max(after, 0)].color;
  const [from, to] = [stops[after - 1], stops[after]];
  const t = (position - from.position) / (to.position - from.position);
  return from.color.map((c, i) => c + (to.color[i] - c) * t) as unknown as Rgb;
}

function measureGradient(gradient: (typeof GRADIENTS)[number]): Measurement {
  const stops = gradientStops(gradient.token);
  const foreground = resolveRgb(tokens, gradient.foreground);
  let worst = Infinity;
  let worstAt = 0;
  for (let percent = 0; percent <= 100; percent += 1) {
    const ratio = contrast(foreground, colorAt(stops, percent / 100));
    if (ratio < worst) [worst, worstAt] = [ratio, percent];
  }
  return {
    mode: "any",
    foreground: gradient.foreground,
    background: `${gradient.token} at ${worstAt} %`,
    ratio: worst,
    limit: gradient.limit,
    tight: worst < gradient.limit + TIGHT_MARGIN,
  };
}

function describePair(m: Measurement): string {
  return `${m.foreground} on ${m.background} (${m.mode}): ${m.ratio.toFixed(2)} : 1, limit ${m.limit} : 1`;
}

function failures(measurements: Measurement[]): string[] {
  return measurements.filter((m) => m.ratio < m.limit).map((m) => `FAIL ${describePair(m)}`);
}

describe("WCAG 2.2 AA contrast of designs/tokens/tokens.json", () => {
  for (const mode of MODES) {
    describe(mode, () => {
      for (const rule of RULES) {
        it(rule.name, () => {
          const measurements = measure(mode, rule);
          expect(measurements.length).toBeGreaterThan(0);
          for (const m of measurements.filter((x) => x.tight)) {
            console.info(`tight: ${describePair(m)}`);
          }
          expect(failures(measurements), failures(measurements).join("\n")).toEqual([]);
        });
      }
    });
  }

  describe("gradients (white text at every 1 % step)", () => {
    for (const gradient of GRADIENTS) {
      it(gradient.token, () => {
        const m = measureGradient(gradient);
        if (m.tight) console.info(`tight: ${describePair(m)}`);
        expect(failures([m]), failures([m]).join("\n")).toEqual([]);
      });
    }
  });

  it("covers every semantic color token or lists it as an exception", () => {
    for (const mode of MODES) {
      const used = new Set<string>();
      for (const rule of RULES) {
        [...select(mode, rule.foreground), ...select(mode, rule.background)].forEach((t) => used.add(t));
      }
      const unchecked = tokensOf(mode).filter((t) => !used.has(t) && !EXCEPTIONS.includes(t));
      expect(unchecked, `Tokens without a contrast rule in ${mode}`).toEqual([]);
    }
  });

  it("keeps every measured pair at or above its limit, tight or not", () => {
    for (const mode of MODES) {
      const measurements = RULES.flatMap((rule) => measure(mode, rule));
      expect(measurements.filter((m) => m.ratio < m.limit)).toEqual([]);
      expect(measurements.filter((m) => m.tight).every((m) => m.ratio >= m.limit)).toBe(true);
    }
  });
});
