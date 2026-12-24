import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

const read = (relative: string) => readFileSync(new URL(relative, import.meta.url), "utf8");

// Leert Kommentare und liefert je Block (`:root` hell, `:root` im dunklen Medium) die Zuweisungen.
function declarations(css: string): { light: Map<string, string>; dark: Map<string, string> } {
  const stripped = css.replace(/\/\*[\s\S]*?\*\//g, "");
  const darkStart = stripped.indexOf("@media (prefers-color-scheme: dark)");
  const lightPart = darkStart >= 0 ? stripped.slice(0, darkStart) : stripped;
  const darkPart = darkStart >= 0 ? stripped.slice(darkStart) : "";
  const collect = (part: string) => new Map([...part.matchAll(/(--[a-z0-9-]+)\s*:\s*([^;]+);/g)].map((m) => [m[1]!, m[2]!.trim()] as const));
  return { light: collect(lightPart), dark: collect(darkPart) };
}

describe("offline.html", () => {
  const html = read("../../../static/offline.html");
  const block = /\/\* tokens:begin \*\/([\s\S]*?)\/\* tokens:end \*\//.exec(html)?.[1] ?? "";
  const own = declarations(block);
  const tokens = declarations(read("../tokens/tokens.css"));

  it("trägt Token-Werte, die mit tokens.css übereinstimmen", () => {
    expect(own.light.size).toBeGreaterThan(10);
    for (const [name, value] of own.light) expect(tokens.light.get(name), name).toBe(value);
    expect(own.dark.size).toBeGreaterThan(0);
    for (const [name, value] of own.dark) expect(tokens.dark.get(name), `${name} (dunkel)`).toBe(value);
  });

  it("verwendet nur Variablen, die der Token-Block definiert", () => {
    const defined = new Set(own.light.keys());
    const used = [...html.replace(block, "").matchAll(/var\((--[a-z0-9-]+)\)/g)].map((m) => m[1]!);
    expect(used.length).toBeGreaterThan(0);
    for (const name of used) expect(defined.has(name), name).toBe(true);
  });

  it("lädt nichts nach", () => {
    expect(html).not.toMatch(/\b(src|href)="(?!#)/);
    expect(html).not.toMatch(/url\((?!#)/);
    expect(html).not.toMatch(/@import/);
  });
});

describe("manifest.webmanifest", () => {
  const manifest = JSON.parse(read("../../../static/manifest.webmanifest")) as Record<string, unknown>;
  const tokens = declarations(read("../tokens/tokens.css"));

  it("nimmt Theme- und Hintergrundfarbe aus den Tokens", () => {
    expect(manifest.theme_color).toBe(tokens.light.get("--bg-page"));
    expect(manifest.background_color).toBe(tokens.light.get("--bg-page"));
    expect(manifest.display).toBe("standalone");
  });

  it("nennt Symbole 192 und 512, die als Dateien vorliegen", () => {
    const icons = manifest.icons as { src: string; sizes: string }[];
    expect(icons.map((icon) => icon.sizes)).toEqual(["192x192", "512x512"]);
    for (const icon of icons) {
      const png = readFileSync(new URL(`../../../static${icon.src}`, import.meta.url));
      const [size] = icon.sizes.split("x").map(Number);
      expect(png.readUInt32BE(16)).toBe(size);
      expect(png.readUInt32BE(20)).toBe(size);
    }
  });
});
