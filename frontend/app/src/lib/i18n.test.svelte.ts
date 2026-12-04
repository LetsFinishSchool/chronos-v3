import { beforeEach, describe, expect, it } from "vitest";
import { language, setLanguage, t } from "#lib/i18n";

// Die Startsprache folgt der Locale des Rechners, daher vor jedem Test festlegen.
beforeEach(() => setLanguage("de"));

describe("Sprachwechsel", () => {
  it("liefert nach setLanguage(\"en\") den englischen Text", () => {
    expect(t("error-not-found-title")).toBe("Seite nicht gefunden");
    setLanguage("en");
    expect(language()).toBe("en");
    expect(t("error-not-found-title")).toBe("Page not found");
  });

  it("aktualisiert $derived beim Wechsel", () => {
    const cleanup = $effect.root(() => {
      const title = $derived(t("start-intro"));
      const read = () => title;
      const before = read();
      setLanguage("en");
      expect(read()).not.toBe(before);
      expect(read()).toBe("Plan appointments with your leadership team and collect responses.");
    });
    cleanup();
  });

  it("setzt <html lang>", () => {
    const html = { lang: "de" };
    (globalThis as { document?: unknown }).document = { documentElement: html };
    try {
      setLanguage("en");
      expect(html.lang).toBe("en");
    } finally {
      delete (globalThis as { document?: unknown }).document;
    }
  });

  it("Gegenprobe: ein unbekannter Schlüssel ist ein Typfehler (npm run check)", () => {
    // @ts-expect-error Schlüssel steht nicht in de/ui.ftl
    const text = t("gibt-es-nicht");
    expect(text).toBe("gibt-es-nicht");
  });

  it("lehnt einen unbekannten Tag ab und behält die Sprache", () => {
    expect(() => setLanguage("fr")).toThrow(/Unbekannte Sprache/);
    expect(language()).toBe("de");
  });
});
