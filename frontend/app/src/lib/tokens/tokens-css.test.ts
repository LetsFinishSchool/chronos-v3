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
      "--typography-family: Inter;",
      "--typography-heading-h1-font-size: 30px;",
      "--typography-heading-h1-font-weight: 700;",
      "--typography-heading-h1-line-height: 38px;",
      "--size-text-max: 576px;",
    ]) {
      expect(css).toContain(expected);
    }
  });

  it("legt die Symbolgrößen auf 16, 20 und 24 px fest", () => {
    for (const expected of ["--size-icon-sm: 16px;", "--size-icon-md: 20px;", "--size-icon-lg: 24px;"]) {
      expect(css).toContain(expected);
    }
  });
});
