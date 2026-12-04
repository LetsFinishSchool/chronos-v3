import { describe, expect, it, vi } from "vitest";
import { createBundle, detectLanguage, translate } from "#lib/catalog";
import { compareCatalogs, describeCatalog } from "#lib/catalog-check";
import deUi from "../../../../i18n/de/ui.ftl?raw";
import enUi from "../../../../i18n/en/ui.ftl?raw";

const CATALOGS = { de: deUi, en: enUi };

describe("Kataloge unter i18n/", () => {
  it("parsen ohne Syntaxfehler", () => {
    for (const source of Object.values(CATALOGS)) expect(() => describeCatalog(source)).not.toThrow();
  });

  it("enthalten dieselben Nachrichten mit denselben Variablen", () => {
    expect(compareCatalogs(CATALOGS, "de")).toEqual([]);
  });
});

describe("Katalogprüfung (Gegenproben auf Zeichenketten)", () => {
  it("meldet einen Syntaxfehler", () => {
    expect(() => describeCatalog("ok = Text\nkaputt = { $x")).toThrow(/Syntaxfehler/);
  });

  it("meldet eine fehlende Nachricht", () => {
    expect(compareCatalogs({ de: "a = A\nb = B", en: "a = A" }, "de")).toEqual(["en: Nachricht b fehlt"]);
  });

  it("meldet eine überzählige Nachricht", () => {
    expect(compareCatalogs({ de: "a = A", en: "a = A\nb = B" }, "de")).toEqual(["en: Nachricht b gibt es in de nicht"]);
  });

  it("meldet abweichende Variablen, auch in Selektoren", () => {
    const de = "n = { $count ->\n    [one] ein { $name }\n   *[other] { $count } { $name }\n}";
    const en = "n = { $count ->\n    [one] one\n   *[other] { $count } things\n}";
    expect(compareCatalogs({ de, en }, "de")).toEqual(["en: n hat andere Variablen (count) als de (count, name)"]);
  });

  it("erfasst Variablen in Funktionsaufrufen und verschachtelten Platzhaltern", () => {
    const de = "a = { NUMBER($count) } { { $name } }";
    expect(compareCatalogs({ de, en: "a = x" }, "de")).toEqual(["en: a hat andere Variablen () als de (count, name)"]);
  });

  it("akzeptiert gleiche Variablen in anderer Reihenfolge", () => {
    expect(compareCatalogs({ de: "a = { $x } { $y }", en: "a = { $y } { $x }" }, "de")).toEqual([]);
  });
});

describe("translate", () => {
  const fixture = (tag: string, source: string) => [tag, createBundle(tag, source)] as const;
  const bundles = new Map([
    fixture("de", "hallo = Hallo { $name }\nnur-de = Nur Deutsch\nanzahl = { $count ->\n    [one] { $count } Termin\n   *[other] { $count } Termine\n}"),
    fixture("en", "hallo = Hello { $name }\nanzahl = { $count ->\n    [one] { $count } appointment\n   *[other] { $count } appointments\n}"),
  ]);

  it("setzt Variablen ein, ohne Isolierungszeichen", () => {
    expect(translate(bundles, "en", "de", "hallo", { name: "Ada" })).toBe("Hello Ada");
  });

  it("wählt den Plural je Sprache", () => {
    expect(translate(bundles, "de", "de", "anzahl", { count: 1 })).toBe("1 Termin");
    expect(translate(bundles, "de", "de", "anzahl", { count: 3 })).toBe("3 Termine");
    expect(translate(bundles, "en", "de", "anzahl", { count: 1 })).toBe("1 appointment");
    expect(translate(bundles, "en", "de", "anzahl", { count: 0 })).toBe("0 appointments");
  });

  it("fällt auf de zurück, wenn die Nachricht in der Sprache fehlt", () => {
    expect(translate(bundles, "en", "de", "nur-de")).toBe("Nur Deutsch");
  });

  it("gibt die Kennung zurück und meldet, wenn die Nachricht nirgends steht", () => {
    const error = vi.spyOn(console, "error").mockImplementation(() => {});
    expect(translate(bundles, "en", "de", "gibt-es-nicht")).toBe("gibt-es-nicht");
    expect(error).toHaveBeenCalledOnce();
    error.mockRestore();
  });

  it("meldet eine fehlende Variable", () => {
    const error = vi.spyOn(console, "error").mockImplementation(() => {});
    translate(bundles, "de", "de", "hallo");
    expect(error).toHaveBeenCalledOnce();
    error.mockRestore();
  });

  it("lehnt einen Katalog mit doppelter Kennung ab", () => {
    expect(() => createBundle("de", "a = A\na = B")).toThrow(/Katalog de/);
  });
});

describe("detectLanguage", () => {
  const available = ["de", "en"];

  it("wählt die erste vorhandene Sprache der Browserliste", () => {
    expect(detectLanguage(["fr-FR", "en-GB", "de"], available, "de")).toBe("en");
    expect(detectLanguage(["de-AT"], available, "de")).toBe("de");
  });

  it("fällt auf de zurück, wenn keine Sprache passt oder die Liste leer ist", () => {
    expect(detectLanguage(["fr-FR"], available, "de")).toBe("de");
    expect(detectLanguage([], available, "de")).toBe("de");
  });
});
