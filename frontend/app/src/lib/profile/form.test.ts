import { describe, expect, it } from "vitest";
import { BROWSER_CHOICE, DISPLAY_NAME_MAX_CHARS, languageFromChoice, languageName, languageOptions, selectableLanguage, validateDisplayName } from "./form";

describe("validateDisplayName", () => {
  it("verlangt einen Namen", () => {
    expect(validateDisplayName("")).toBe("required");
    expect(validateDisplayName("   ")).toBe("required");
  });

  it("zählt getrimmte Unicode-Zeichen", () => {
    expect(validateDisplayName(` ${"a".repeat(DISPLAY_NAME_MAX_CHARS)} `)).toBeUndefined();
    expect(validateDisplayName("a".repeat(DISPLAY_NAME_MAX_CHARS + 1))).toBe("too-long");
    expect(validateDisplayName("😀".repeat(DISPLAY_NAME_MAX_CHARS))).toBeUndefined();
    expect(validateDisplayName("😀".repeat(DISPLAY_NAME_MAX_CHARS + 1))).toBe("too-long");
  });
});

describe("Sprachauswahl", () => {
  it("nennt die Sprachen in ihrer eigenen Sprache", () => {
    expect(languageName("de")).toBe("Deutsch");
    expect(languageName("en")).toBe("English");
    expect(languageOptions()).toEqual([
      { value: "de", label: "Deutsch" },
      { value: "en", label: "English" },
    ]);
  });

  it("bildet „Wie der Browser“ auf null ab", () => {
    expect(languageFromChoice(BROWSER_CHOICE)).toBeNull();
    expect(languageFromChoice("en")).toBe("en");
  });

  it("zeigt „Wie der Browser“ bei fehlendem oder unbekanntem Wert", () => {
    expect(selectableLanguage(null)).toBe(BROWSER_CHOICE);
    expect(selectableLanguage("fr")).toBe(BROWSER_CHOICE);
    expect(selectableLanguage("de")).toBe("de");
  });
});
