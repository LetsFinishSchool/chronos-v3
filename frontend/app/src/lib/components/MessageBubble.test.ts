import { createRawSnippet } from "svelte";
import { render } from "svelte/server";
import { beforeEach, expect, test } from "vitest";
import { setLanguage } from "#lib/i18n";
import MessageBubble from "./MessageBubble.svelte";

const text = createRawSnippet(() => ({ render: () => "<span>Ich bringe Kuchen mit.</span>" }));
const menu = createRawSnippet(() => ({ render: () => '<button type="button">Weitere Aktionen</button>' }));

beforeEach(() => setLanguage("de"));

function html(props: Record<string, unknown>) {
  return render(MessageBubble, { props: { time: "09:15", datetime: "2026-12-11T09:15:00Z", ...props } } as never).body;
}

test("fremd: Name, Zeit im time-Element und Text", () => {
  const out = html({ variant: "other", name: "Emma Brandt", children: text });
  expect(out).toContain("Emma Brandt");
  expect(out).toMatch(/<time class="time[^"]*" datetime="2026-12-11T09:15:00Z">09:15<\/time>/);
  expect(out).toContain("Ich bringe Kuchen mit.");
  expect(out).toContain("class=\"row other");
});

test("fremd ohne Anzeigename: Rückfall „Unbekannt“", () => {
  const out = html({ variant: "other", children: text });
  expect(out).toContain("Unbekannt");
});

test("eigen: Name „Du“ und eigene Ausrichtung", () => {
  const out = html({ variant: "own", children: text });
  expect(out).toContain(">Du<");
  expect(out).toContain("class=\"row own");
});

test("Menü-Button steht außerhalb der Blase; ohne Menü gibt es keinen Platz dafür", () => {
  const withMenu = html({ variant: "other", name: "A", children: text, menu });
  expect(withMenu.indexOf("Weitere Aktionen")).toBeGreaterThan(withMenu.indexOf("Kuchen"));
  expect(withMenu).toMatch(/<div class="menu[^"]*"><button/);
  expect(html({ variant: "other", name: "A", children: text })).not.toContain('class="menu');
});

test("gemeldet: Hinweis als Text mit Symbol, an der Blase per aria-describedby", () => {
  const out = html({ variant: "other", name: "Jonas", reported: true, children: text });
  const id = /class="bubble[^"]*" aria-describedby="([^"]+)"/.exec(out)?.[1];
  expect(id).toBeTruthy();
  expect(out).toMatch(new RegExp(`<p id="${id}"[^>]*>[\\s\\S]*?<svg[^>]*aria-hidden="true"[\\s\\S]*Von dir gemeldet`));
});

test("ohne Meldung gibt es weder Hinweis noch aria-describedby", () => {
  const out = html({ variant: "own", children: text });
  expect(out).not.toContain("Von dir gemeldet");
  expect(out).not.toContain("aria-describedby");
});

test("gelöscht: Platzhalter ohne Name, Zeit und Menü", () => {
  const out = html({ variant: "deleted" });
  expect(out).toContain("Nachricht gelöscht");
  expect(out).not.toContain("<time");
  expect(out).not.toContain("class=\"name");
});

test.each(["moved", "place", "cancelled", "reinstated"] as const)("System %s: Symbol, Text und Zeit, ohne Name und Menü", (kind) => {
  const out = html({ variant: "system", kind, children: text, menu });
  expect(out).toMatch(/<svg\b[^>]*aria-hidden="true"/);
  expect(out).toContain("Ich bringe Kuchen mit.");
  expect(out).toContain("<time");
  expect(out).not.toContain("class=\"name");
  expect(out).not.toContain("Weitere Aktionen");
});

test("die vier Systemarten haben verschiedene Symbole", () => {
  const svgs = (["moved", "place", "cancelled", "reinstated"] as const).map((kind) => /<svg[\s\S]*?<\/svg>/.exec(html({ variant: "system", kind, children: text }))![0]);
  expect(new Set(svgs).size).toBe(4);
});
