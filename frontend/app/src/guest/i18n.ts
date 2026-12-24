import { createBundle, detectLanguage, translate, type MessageArgs } from "#lib/catalog";
import deGuest from "../../../../i18n/de/guest.ftl?raw";
import enGuest from "../../../../i18n/en/guest.ftl?raw";

// Eigener kleiner Katalog (ADR-007 G-4): Die Gastseite lädt nicht den Katalog der Oberfläche. Eine neue Sprache braucht ein Verzeichnis unter i18n/ und einen Eintrag hier.
const sources = { de: deGuest, en: enGuest };

const FALLBACK = "de";
const bundles = new Map(Object.entries(sources).map(([tag, source]) => [tag, createBundle(tag, source)]));

let current = FALLBACK;

/** Wählt die Sprache nach der Browsersprache, Rückfall Deutsch; setzt `lang` am Dokument. */
export function useBrowserLanguage(requested: readonly string[] = typeof navigator === "undefined" ? [] : navigator.languages): string {
  current = detectLanguage(requested, [...bundles.keys()], FALLBACK);
  if (typeof document !== "undefined") document.documentElement.lang = current;
  return current;
}

export function language(): string {
  return current;
}

export function t(key: string, args?: MessageArgs): string {
  return translate(bundles, current, FALLBACK, key, args);
}
