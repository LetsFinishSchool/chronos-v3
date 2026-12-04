import { negotiateLanguages } from "@fluent/langneg";
import { FluentBundle, FluentResource, type FluentVariable } from "@fluent/bundle";

export type MessageArgs = Record<string, FluentVariable>;

// Ohne Isolierungszeichen um Platzhalter: de und en sind LTR, und die Zeichen stören die Namensprüfung der Playwright-Rollenabfragen. Bei einer RTL-Sprache neu prüfen.
export function createBundle(tag: string, source: string): FluentBundle {
  const bundle = new FluentBundle(tag, { useIsolating: false });
  const errors = bundle.addResource(new FluentResource(source));
  if (errors.length > 0) throw new Error(`Katalog ${tag}: ${errors.map(String).join("; ")}`);
  return bundle;
}

export function translate(
  bundles: ReadonlyMap<string, FluentBundle>,
  tag: string,
  fallbackTag: string,
  key: string,
  args?: MessageArgs,
): string {
  for (const candidate of [tag, fallbackTag]) {
    const bundle = bundles.get(candidate);
    const pattern = bundle?.getMessage(key)?.value;
    if (!bundle || !pattern) continue;
    const errors: Error[] = [];
    const text = bundle.formatPattern(pattern, args, errors);
    for (const error of errors) console.error(`Katalog ${candidate}, ${key}: ${error.message}`);
    return text;
  }
  console.error(`Nachricht fehlt in allen Katalogen: ${key}`);
  return key;
}

export function detectLanguage(requested: readonly string[], available: readonly string[], fallback: string): string {
  return negotiateLanguages(requested, available, { defaultLocale: fallback, strategy: "lookup" })[0];
}
