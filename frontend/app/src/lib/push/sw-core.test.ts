import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

interface Core {
  parsePush(raw: string | null, origin: string, languages: string[]): { title: string; options: { body: string; data: { url: string } } };
  safeUrl(raw: unknown, origin: string): string;
  pickLanguage(languages: string[]): string;
}

function load(): Core {
  const scope: { chronosSw?: Core } = {};
  new Function("self", readFileSync(new URL("../../../static/sw-core.js", import.meta.url), "utf8"))(scope);
  return scope.chronosSw!;
}

const ORIGIN = "https://chronos.example";
const core = load();

describe("parsePush", () => {
  it("übernimmt Titel, Text und Adresse einer gültigen Nutzlast", () => {
    const raw = JSON.stringify({ title: "Probe", body: "Heute 18 Uhr", url: "/termine/42?x=1#a" });
    expect(core.parsePush(raw, ORIGIN, ["de"])).toEqual({
      title: "Probe",
      options: { body: "Heute 18 Uhr", data: { url: "/termine/42?x=1#a" } },
    });
  });

  it.each([null, "", "{", "kein json", "[]", "42", "null"])("zeigt bei leerer oder kaputter Nutzlast %j den generischen Text", (raw) => {
    expect(core.parsePush(raw, ORIGIN, ["en-US"])).toEqual({
      title: "Chronos",
      options: { body: "There is news in Chronos.", data: { url: "/" } },
    });
  });

  it("wählt den generischen Text nach Sprache mit Rückfall Deutsch", () => {
    expect(core.parsePush(null, ORIGIN, ["fr", "de-AT"]).options.body).toBe("Es gibt Neuigkeiten in Chronos.");
    expect(core.parsePush(null, ORIGIN, ["fr"]).options.body).toBe("Es gibt Neuigkeiten in Chronos.");
    expect(core.parsePush(null, ORIGIN, []).options.body).toBe("Es gibt Neuigkeiten in Chronos.");
  });

  it("ergänzt einen fehlenden Titel und ignoriert Felder falschen Typs", () => {
    const parsed = core.parsePush(JSON.stringify({ body: "Nur Text", title: 5, url: 7 }), ORIGIN, ["de"]);
    expect(parsed.title).toBe("Chronos");
    expect(parsed.options).toEqual({ body: "Nur Text", data: { url: "/" } });
  });

  it("kürzt überlange Texte", () => {
    const parsed = core.parsePush(JSON.stringify({ title: "t".repeat(500), body: "b".repeat(2000) }), ORIGIN, ["de"]);
    expect(parsed.title).toHaveLength(100);
    expect(parsed.options.body).toHaveLength(300);
  });
});

describe("safeUrl", () => {
  it("lässt Pfade und gleiche Herkunft zu", () => {
    expect(core.safeUrl("/termine/1", ORIGIN)).toBe("/termine/1");
    expect(core.safeUrl(`${ORIGIN}/profil?a=b#c`, ORIGIN)).toBe("/profil?a=b#c");
    expect(core.safeUrl("termine", ORIGIN)).toBe("/termine");
  });

  it.each([
    "https://evil.example/x",
    "http://chronos.example/x",
    "//evil.example/x",
    "javascript:alert(1)",
    "data:text/html,x",
    "https://chronos.example.evil.example/",
    "https://evil.example\\@chronos.example/",
    "",
    undefined,
    7,
  ])("fällt bei %j auf / zurück", (raw) => {
    expect(core.safeUrl(raw, ORIGIN)).toBe("/");
  });

  it.each(["/.//evil.example/x", "/\\evil.example"])("liefert für %j nie einen Pfad, der mit // beginnt", (raw) => {
    expect(core.safeUrl(raw, ORIGIN).startsWith("//")).toBe(false);
  });
});
