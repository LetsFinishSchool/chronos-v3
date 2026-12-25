import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { compareCatalogs, describeCatalog } from "#lib/catalog-check";
import deGuest from "../../../../i18n/de/guest.ftl?raw";
import enGuest from "../../../../i18n/en/guest.ftl?raw";
import { language, t, useBrowserLanguage } from "./i18n";

describe("Katalog der Gastseite", () => {
  it("parst und ist in de und en gleich vollständig", () => {
    expect(() => describeCatalog(deGuest)).not.toThrow();
    expect(compareCatalogs({ de: deGuest, en: enGuest }, "de")).toEqual([]);
  });

  it("enthält jeden Schlüssel, den der Quelltext benutzt, und keinen ungenutzten", () => {
    const dir = new URL(".", import.meta.url).pathname;
    const sources = readdirSync(dir)
      .filter((file) => /\.(svelte|ts)$/.test(file) && !file.endsWith(".test.ts"))
      .map((file) => readFileSync(join(dir, file), "utf8"))
      .join("\n");
    const used = new Set([...sources.matchAll(/\bt\(\s*"(guest-[a-z-]+)"/g)].map((match) => match[1]));
    const defined = new Set(describeCatalog(deGuest).keys());
    expect([...used].filter((key) => !defined.has(key))).toEqual([]);
    expect([...defined].filter((key) => !used.has(key))).toEqual([]);
  });

  it("ist klein (G-4: eigener kleiner Katalog, höchstens 50 Einträge)", () => {
    expect(describeCatalog(deGuest).size).toBeLessThanOrEqual(50);
  });
});

describe("Sprachwahl", () => {
  it("folgt der Browsersprache", () => {
    expect(useBrowserLanguage(["en-GB", "de"])).toBe("en");
    expect(t("guest-continue")).toBe("Continue");
  });

  it("fällt auf Deutsch zurück", () => {
    expect(useBrowserLanguage(["fr-FR"])).toBe("de");
    expect(language()).toBe("de");
    expect(t("guest-continue")).toBe("Weiter");
    expect(useBrowserLanguage([])).toBe("de");
  });

  it("setzt Platzhalter ein", () => {
    useBrowserLanguage(["de"]);
    expect(t("guest-name-error-too-long", { max: 64 })).toBe("Der Name darf höchstens 64 Zeichen lang sein.");
  });
});
