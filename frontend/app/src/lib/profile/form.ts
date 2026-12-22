import { availableLanguages } from "#lib/i18n";

/** Spiegel von `PERSON_NAME_MAX_CHARS` im Server (#308); verbindlich bleibt dessen Prüfung. */
export const DISPLAY_NAME_MAX_CHARS = 64;

export type NameError = "required" | "too-long";

/** Zählt Unicode-Zeichen wie der Server (`maxlength` zählt UTF-16-Einheiten und ist nur Komfort). */
export function validateDisplayName(raw: string): NameError | undefined {
  const length = [...raw.trim()].length;
  if (length === 0) return "required";
  if (length > DISPLAY_NAME_MAX_CHARS) return "too-long";
  return undefined;
}

/** Wert der Auswahl für „Wie der Browser“ (gespeichert als `null`). */
export const BROWSER_CHOICE = "";

export function languageChoice(language: string | null): string {
  return language ?? BROWSER_CHOICE;
}

export function languageFromChoice(choice: string): string | null {
  return choice === BROWSER_CHOICE ? null : choice;
}

/** Name einer Sprache in ihrer eigenen Sprache; der Anfang groß, weil Intl ihn je nach Sprache klein schreibt. */
export function languageName(tag: string): string {
  let name = tag;
  try {
    name = new Intl.DisplayNames([tag], { type: "language" }).of(tag) ?? tag;
  } catch {
    // Ein unbekanntes Tag bleibt als Kennung sichtbar.
  }
  return name.charAt(0).toLocaleUpperCase(tag) + name.slice(1);
}

export function languageOptions(): { value: string; label: string }[] {
  return availableLanguages().map((tag) => ({ value: tag, label: languageName(tag) }));
}

/** Hat die Person eine gespeicherte Sprache, die kein Katalog kennt, zeigt die Auswahl „Wie der Browser“. */
export function selectableLanguage(language: string | null): string {
  return language !== null && availableLanguages().includes(language) ? language : BROWSER_CHOICE;
}
