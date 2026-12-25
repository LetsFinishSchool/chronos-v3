import { render } from "svelte/server";
import { expect, test } from "vitest";
import TextArea from "./TextArea.svelte";

function html(props: Record<string, unknown>) {
  return render(TextArea, { props: { label: "Notiz", ...props } } as never).body;
}

test("ohne Zähler-Slot bleibt der Aufbau: Hinweis direkt unter dem Feld, nur die Meldung in aria-describedby", () => {
  const out = html({ hint: "Höchstens 500 Zeichen.", maxlength: 500 });
  expect(out).not.toContain("footer");
  expect(out).not.toContain("aside");
  expect(out).toMatch(/<textarea[^>]*maxlength="500"/);
  const ids = /<textarea[^>]*aria-describedby="([^"]+)"/.exec(out)?.[1].split(" ");
  expect(ids).toHaveLength(1);
  expect(out).toContain(`<p id="${ids![0]}"`);
});

test("ohne Hinweis und Fehler gibt es kein aria-describedby", () => {
  expect(html({})).not.toContain("aria-describedby");
});
