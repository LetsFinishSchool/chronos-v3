import { expect, test } from "vitest";

const sources = import.meta.glob("./*.svelte", { query: "?raw", import: "default", eager: true }) as Record<string, string>;

const LITERAL_COLOR = /#[0-9a-fA-F]{3,8}\b|\brgba?\(|\bhsla?\(/;

test("es gibt Komponenten zu prüfen", () => {
  expect(Object.keys(sources).length).toBeGreaterThanOrEqual(5);
});

test.each(Object.entries(sources))("%s enthält keine Hex-, rgb()- oder hsl()-Farbwerte", (_file, source) => {
  expect(source).not.toMatch(LITERAL_COLOR);
});
