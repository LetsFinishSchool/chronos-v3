import { createBundle, detectLanguage, translate, type MessageArgs } from "#lib/catalog";
import type { MessageKey } from "#lib/message-keys";
import deUi from "../../../../i18n/de/ui.ftl?raw";
import enUi from "../../../../i18n/en/ui.ftl?raw";

// `app-name` und `app-loading` stehen zusätzlich von Hand in src/app.html (dort läuft vor dem Skript kein t()), immer auf Deutsch; beide Stellen gemeinsam ändern.
// Eine neue Sprache braucht ein Verzeichnis unter i18n/ und einen Eintrag hier.
const sources = { de: deUi, en: enUi };

const FALLBACK = "de";
const bundles = new Map(Object.entries(sources).map(([tag, source]) => [tag, createBundle(tag, source)]));
const available = [...bundles.keys()];

function detect(): string {
  const requested = typeof navigator === "undefined" ? [] : navigator.languages;
  return detectLanguage(requested, available, FALLBACK);
}

let current = $state(FALLBACK);

export function setLanguage(tag: string): void {
  if (!bundles.has(tag)) throw new Error(`Unbekannte Sprache: ${tag}`);
  current = tag;
  if (typeof document !== "undefined") document.documentElement.lang = tag;
}

export function availableLanguages(): readonly string[] {
  return available;
}

/** Zurück zur Browsersprache (Rückfall `de`), etwa wenn die Person „Wie der Browser“ wählt. */
export function useBrowserLanguage(): void {
  setLanguage(detect());
}

export function language(): string {
  return current;
}

export function t(key: MessageKey, args?: MessageArgs): string {
  return translate(bundles, current, FALLBACK, key, args);
}

/** Für Schlüssel, die erst zur Laufzeit entstehen (etwa je Ereignisart); den Rückfall `de` kennt jede Sprache. */
export function hasMessage(key: string): boolean {
  return bundles.get(FALLBACK)?.hasMessage(key) ?? false;
}

setLanguage(detect());
