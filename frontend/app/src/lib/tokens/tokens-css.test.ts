import { describe, expect, it } from "vitest";
import committed from "./tokens.css?raw";
import tokens from "../../../../../designs/tokens/tokens.json";
import { generateCss, variableName } from "./generate-css.ts";
import { colorTokenPaths, type TokenTree } from "./resolve.ts";

const tree = tokens as unknown as TokenTree;
const css = generateCss(tree);
const DARK_BLOCK = /@media \(prefers-color-scheme: dark\) \{([\s\S]*?)\n\}/;
const [rootBlock, darkBlock] = [css.replace(DARK_BLOCK, ""), DARK_BLOCK.exec(css)?.[1] ?? ""];

function colorVariables(mode: "light" | "dark"): [string, string][] {
  const prefix = `semantic.${mode}`;
  return colorTokenPaths(tree, prefix).map((path) => [
    variableName(path.slice(prefix.length + 1).split(".")),
    path,
  ]);
}

describe("tokens.css", () => {
  it("entspricht der Ausgabe des Generators", () => {
    expect(committed, "tokens.css ist veraltet: run npm run tokens:css").toBe(css);
  });

  it.each(["light", "dark"] as const)("hat für jeden semantischen Token (%s) eine Variable", (mode) => {
    const variables = colorVariables(mode);
    expect(variables.length).toBeGreaterThan(0);
    const block = mode === "light" ? rootBlock : darkBlock;
    for (const [name] of variables) expect(block).toContain(`  ${name}: #`);
  });

  it("gibt Primitive und Breakpoints nicht aus", () => {
    expect(css).not.toMatch(/--primitive/);
    expect(css).not.toMatch(/--breakpoint/);
  });

  it("legt dunkle Werte nur in den Block prefers-color-scheme: dark", () => {
    const darkNames = colorVariables("dark").map(([name]) => name);
    expect(darkBlock.match(/--[\w-]+(?=:)/g)).toEqual(darkNames);
    expect(rootBlock.match(/--[\w-]+(?=:)/g)).toEqual(expect.arrayContaining(darkNames));
    expect(css.match(/^\s*--bg-page:/gm)).toHaveLength(2);
    expect(css).toContain("color-scheme: light dark;");
  });

  it("schreibt Abstände, Radien, Schatten, Verläufe, Typografie", () => {
    for (const expected of [
      "--space-4: 16px;",
      "--radius-md: 8px;",
      "--shadow-sm: 0px 1px 3px 0px #0000001A, 0px 1px 2px -1px #0000001A;",
      "--gradient-brand: linear-gradient(to right, #9333EA 0%, #BE185D 100%);",
      "--overlay-white-20: #FFFFFF33;",
      "--typography-family: Inter, system-ui, sans-serif;",
      "--typography-heading-h1-font-family: Nunito, system-ui, sans-serif;",
      "--typography-heading-h1-font-size: 32px;",
      "--typography-heading-h1-font-weight: 800;",
      "--typography-heading-h1-line-height: 40px;",
      "--typography-heading-h1-letter-spacing: -0.005em;",
      "--size-text-max: 576px;",
    ]) {
      expect(css).toContain(expected);
    }
  });

  it("stellt die Tokens von Lagerfeuer bereit", () => {
    for (const expected of [
      "--radius-xl: 20px;",
      "--size-nav-rail: 96px;",
      "--size-control: 44px;",
      "--motion-duration-short: 140ms;",
      "--size-date-tile: 52px;",
      "--size-date-tile-large: 68px;",
      "--motion-easing-standard: cubic-bezier(0.2, 0, 0, 1);",
      "--shadow-glow: 0px 8px 24px -8px #5B47381F, 0px 2px 6px -2px #5B473814;",
      "--gradient-glow: linear-gradient(to right, #A855F7 0%, #F472A6 55%, #FB9A4B 100%);",
      "--overlay-scrim: #1A14108C;",
      "--typography-family-display: Nunito, system-ui, sans-serif;",
    ]) {
      expect(css).toContain(expected);
    }
    expect(css).not.toMatch(/--size-wide-max/);
  });

  it("legt die Symbolgrößen auf 16, 20 und 24 px fest", () => {
    for (const expected of ["--size-icon-sm: 16px;", "--size-icon-md: 20px;", "--size-icon-lg: 24px;"]) {
      expect(css).toContain(expected);
    }
  });

  describe("Typen aus Lagerfeuer", () => {
    const synthetic = generateCss({
      semantic: { light: {}, dark: {} },
      typography: {
        style: {
          nav: {
            $type: "typography",
            $value: { fontFamily: "Nunito", fontSize: "16px", lineHeight: "24px", fontWeight: 700, letterSpacing: "0.01em" },
          },
        },
        weight: { bold: { $type: "fontWeight", $value: 700 } },
      },
      motion: {
        "duration-short": { $type: "duration", $value: "140ms" },
        "easing-soft": { $type: "cubicBezier", $value: [0.34, 1.3, 0.64, 1] },
      },
    } as unknown as TokenTree);

    it("schreibt font-family mit Rückfall und letter-spacing eines Textstils", () => {
      expect(synthetic).toContain("--typography-nav-font-family: Nunito, system-ui, sans-serif;");
      expect(synthetic).toContain("--typography-nav-letter-spacing: 0.01em;");
    });

    it("schreibt cubicBezier als cubic-bezier(…)", () => {
      expect(synthetic).toContain("--motion-easing-soft: cubic-bezier(0.34, 1.3, 0.64, 1);");
    });

    it("rundet Verlaufspositionen ohne Gleitkomma-Reste", () => {
      const css = generateCss({
        semantic: { light: {}, dark: {} },
        gradient: { g: { $type: "gradient", $value: [{ color: "#000000", position: 0.55 }, { color: "#FFFFFF", position: 1 }] } },
      } as unknown as TokenTree);
      expect(css).toContain("--gradient-g: linear-gradient(to right, #000000 55%, #FFFFFF 100%);");
    });

    it("schreibt fontWeight und duration als Wert", () => {
      expect(synthetic).toContain("--typography-weight-bold: 700;");
      expect(synthetic).toContain("--motion-duration-short: 140ms;");
    });
  });
});
