import { createRawSnippet } from "svelte";
import { render } from "svelte/server";
import { expect, test } from "vitest";
import Button from "./Button.svelte";

const label = createRawSnippet(() => ({ render: () => "<span>Los</span>" }));

function html(props: Record<string, unknown>) {
  return render(Button, { props: { children: label, ...props } } as never).body;
}

test("ohne href ist es ein Button mit Standardtyp button", () => {
  const out = html({});
  expect(out).toMatch(/<button\b[^>]*\btype="button"/);
  expect(out).not.toContain("<a ");
});

test("mit href ist es ein Link, ohne Button-Attribute", () => {
  const out = html({ href: "/auth/login?return_to=%2F", variant: "secondary" });
  expect(out).toMatch(/<a\b[^>]*\bhref="\/auth\/login\?return_to=%2F"/);
  expect(out).toContain("button secondary");
  expect(out).not.toContain("<button");
  expect(out).not.toContain("type=");
  expect(out).not.toContain("disabled");
});

test("loading setzt disabled und aria-busy", () => {
  const out = html({ loading: true });
  expect(out).toContain("disabled");
  expect(out).toContain('aria-busy="true"');
});
