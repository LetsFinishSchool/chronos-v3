import { render } from "svelte/server";
import { beforeEach, expect, test } from "vitest";
import { setLanguage } from "#lib/i18n";
import CounterTextArea from "./CounterTextArea.svelte";
import { counterLevel, countChars } from "./counter";

beforeEach(() => setLanguage("de"));

function html(props: Record<string, unknown>) {
  return render(CounterTextArea, { props: { label: "Nachricht", maxLength: 10, ...props } } as never).body;
}

test("Stufen: normal, nahe am Limit ab 90 Prozent, über dem Limit erst ab Limit + 1", () => {
  expect(counterLevel(8, 10)).toBe("normal");
  expect(counterLevel(9, 10)).toBe("warn");
  expect(counterLevel(10, 10)).toBe("warn");
  expect(counterLevel(11, 10)).toBe("over");
});

test("gezählt werden Unicode-Zeichen, nicht UTF-16-Einheiten", () => {
  expect(countChars("a😀b")).toBe(3);
  expect(countChars("")).toBe(0);
});

test("der Zähler zeigt „n / max“ und hängt per aria-describedby am Feld", () => {
  const out = html({ value: "Hallo" });
  expect(out).toContain("5 / 10");
  const describedby = /<textarea[^>]*aria-describedby="([^"]+)"/.exec(out)?.[1];
  expect(describedby).toBeTruthy();
  expect(out).toMatch(new RegExp(`<span id="${describedby}" class="counter normal[^"]*"[^>]*>5 / 10</span>`));
});

test("das Feld hat kein maxlength und ist ohne Fehler nicht ungültig", () => {
  const out = html({ value: "Hallo" });
  expect(out).not.toMatch(/<textarea[^>]*maxlength/);
  expect(out).not.toContain("aria-invalid");
});

test("über dem Limit ist das Feld ungültig und zeigt die Standardmeldung", () => {
  const out = html({ value: "12345678901" });
  expect(out).toContain('aria-invalid="true"');
  expect(out).toContain("Höchstens 10 Zeichen erlaubt.");
  expect(out).toContain("11 / 10");
  expect(out).toContain("counter over");
});

test("eine eigene Fehlermeldung ersetzt die Standardmeldung", () => {
  const out = html({ value: "12345678901", error: "Die Nachricht ist zu lang." });
  expect(out).toContain("Die Nachricht ist zu lang.");
  expect(out).not.toContain("Höchstens 10 Zeichen erlaubt.");
});

test("Fehler bei leerem Feld: der Zähler bleibt normal", () => {
  const out = html({ value: "", error: "Bitte eine Nachricht eingeben." });
  expect(out).toContain('aria-invalid="true"');
  expect(out).toContain("0 / 10");
  expect(out).toContain("counter normal");
});

test("deaktiviert: Feld und Zähler sind gedämpft", () => {
  const out = html({ value: "Hallo", disabled: true });
  expect(out).toMatch(/<textarea[^>]*disabled/);
  expect(out).toContain("counter disabled");
});

test("Hinweis und Zähler hängen beide am Feld", () => {
  const out = html({ value: "", hint: "Höchstens 10 Zeichen." });
  const ids = /<textarea[^>]*aria-describedby="([^"]+)"/.exec(out)?.[1].split(" ");
  expect(ids).toHaveLength(2);
});
