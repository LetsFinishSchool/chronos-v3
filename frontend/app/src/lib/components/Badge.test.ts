import { createRawSnippet } from "svelte";
import { render } from "svelte/server";
import { Check } from "@lucide/svelte";
import { expect, test } from "vitest";
import Badge from "./Badge.svelte";

const text = createRawSnippet(() => ({ render: () => "<span>Zugesagt</span>" }));

function html(props: Record<string, unknown>) {
  return render(Badge, { props: { children: text, ...props } } as never).body;
}

test("ohne Symbol steht nur der Text in der Pille", () => {
  const out = html({});
  expect(out).toContain("Zugesagt");
  expect(out).not.toContain("<svg");
});

test("mit Symbol steht es vor dem Text und ist für Hilfstechnik verborgen", () => {
  const out = html({ icon: Check, variant: "success" });
  expect(out).toMatch(/<svg\b[^>]*aria-hidden="true"/);
  expect(out.indexOf("<svg")).toBeLessThan(out.indexOf("Zugesagt"));
});
