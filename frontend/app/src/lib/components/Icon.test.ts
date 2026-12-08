import { CircleX, Info } from "@lucide/svelte";
import { render } from "svelte/server";
import { expect, test } from "vitest";
import tokens from "../tokens/tokens.css?raw";
import Icon from "./Icon.svelte";

const SIZES = { sm: 16, md: 20, lg: 24 } as const;

function svg(props: Parameters<typeof render<typeof Icon>>[1]) {
  return render(Icon, props).body;
}

test("rendert ein SVG, das für Hilfstechnik verborgen ist", () => {
  const html = svg({ props: { icon: Info } });
  expect(html).toMatch(/^(<!--.*?-->)*<svg\b/);
  expect(html).toContain('aria-hidden="true"');
});

test("Farbe ist currentColor, Strichstärke 2 px unabhängig von der Größe", () => {
  const html = svg({ props: { icon: CircleX } });
  expect(html).toContain('stroke="currentColor"');
  expect(html).toContain('stroke-width="2"');
  expect(html).toContain('vector-effect="non-scaling-stroke"');
});

test("ohne Angabe gilt md", () => {
  expect(svg({ props: { icon: Info } })).toContain("var(--size-icon-md)");
});

test.each(Object.entries(SIZES))("Größe %s folgt dem Token --size-icon-%s mit %i px", (size, px) => {
  const html = svg({ props: { icon: Info, size: size as keyof typeof SIZES } });
  expect(html).toContain(`width: var(--size-icon-${size}); height: var(--size-icon-${size});`);
  expect(tokens).toMatch(new RegExp(`--size-icon-${size}:\\s*${px}px;`));
});
