import { render } from "svelte/server";
import { afterEach, expect, test } from "vitest";
import { setLanguage } from "#lib/i18n";
import DateTile from "./DateTile.svelte";
import tokens from "../tokens/tokens.css?raw";

// 14. Dezember 2026, 23:30 UTC: in Berlin schon der 15., in New York noch der 14.
const lateEvening = new Date(Date.UTC(2026, 11, 14, 23, 30));

function html(props: Record<string, unknown>) {
  return render(DateTile, { props: { at: lateEvening, timeZone: "UTC", ...props } } as never).body;
}

function texts(out: string) {
  return [...out.matchAll(/<span class="(?:caption|day)[^"]*">([^<]*)<\/span>/g)].map((m) => m[1]);
}

afterEach(() => setLanguage("de"));

test("die Kachel ist für Hilfstechnik verborgen", () => {
  expect(html({})).toMatch(/<span class="tile default[^"]*" aria-hidden="true"/);
});

test("Wochentag, Tag und Monat stehen untereinander", () => {
  expect(texts(html({}))).toEqual(["Mo", "14", "Dez"]);
});

test("die Größe default und large wählt die Klasse", () => {
  expect(html({})).toMatch(/class="tile default[ "]/);
  expect(html({ size: "large" })).toMatch(/class="tile large[ "]/);
});

test("beide Größen kommen aus den Tokens", () => {
  expect(tokens).toContain("--size-date-tile: 52px;");
  expect(tokens).toContain("--size-date-tile-large: 68px;");
});

test("ein Termin um 23:30 UTC liegt in Berlin am Folgetag", () => {
  expect(texts(html({ timeZone: "Europe/Berlin" }))).toEqual(["Di", "15", "Dez"]);
  expect(texts(html({ timeZone: "America/New_York" }))).toEqual(["Mo", "14", "Dez"]);
});

test("Epochenmikrosekunden und Date ergeben dasselbe", () => {
  const micros = lateEvening.getTime() * 1000;
  expect(html({ at: micros, timeZone: "Europe/Berlin" })).toBe(html({ at: lateEvening, timeZone: "Europe/Berlin" }));
});

test("die Sprache de und en bestimmt die Beschriftung", () => {
  setLanguage("en");
  expect(texts(html({ timeZone: "Europe/Berlin" }))).toEqual(["Tue", "15", "Dec"]);
  setLanguage("de");
  expect(texts(html({ timeZone: "Europe/Berlin" }))).toEqual(["Di", "15", "Dez"]);
});
