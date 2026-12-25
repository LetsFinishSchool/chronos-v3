import { render } from "svelte/server";
import { expect, test } from "vitest";
import ActionMenu from "./ActionMenu.svelte";

const items = [{ label: "Melden", onselect: () => {} }];

function html(props: Record<string, unknown> = {}) {
  return render(ActionMenu, { props: { label: "Weitere Aktionen", items, ...props } } as never).body;
}

test("geschlossen steht nur der Button da, mit Beschriftung und Menü-Hinweisen", () => {
  const out = html();
  expect(out).toMatch(/<button\b[^>]*aria-label="Weitere Aktionen"/);
  expect(out).toContain('aria-haspopup="menu"');
  expect(out).toContain('aria-expanded="false"');
  expect(out).not.toContain("role=\"menu\"");
  expect(out).not.toContain("Melden");
});

test("das Symbol ist für Hilfstechnik verborgen", () => {
  expect(html()).toMatch(/<svg\b[^>]*aria-hidden="true"/);
});
