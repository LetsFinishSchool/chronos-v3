export const LOGIN_PATH = "/auth/login";

const LOGIN_ATTEMPT_KEY = "chronos.login-attempt";
const SIGNED_OUT_KEY = "chronos.signed-out";

// So lange gilt der Anmeldezustand des Servers (Cookie `__Host-chronos_login`); danach ist ein Versuch gescheitert oder verlassen.
export const LOGIN_ATTEMPT_TTL_MS = 10 * 60 * 1000;

export type KeyValueStore = Pick<Storage, "getItem" | "setItem" | "removeItem">;

/** Adresse der Anmeldung mit Rückkehr zu `returnTo` (Pfad mit führendem `/`). */
export function loginUrl(returnTo: string): string {
  return `${LOGIN_PATH}?return_to=${encodeURIComponent(returnTo)}`;
}

/** Pfad und Query der Adresse ohne `login`: Die Meldung einer gescheiterten Anmeldung soll nicht zurückkehren. */
export function returnPath(url: URL): string {
  const search = new URLSearchParams(url.search);
  search.delete("login");
  const query = search.toString();
  return query ? `${url.pathname}?${query}` : url.pathname;
}

// Der Speicher kann fehlen oder werfen (privates Fenster, gesperrte Website-Daten).
function attempt<T>(fallback: T, action: () => T): T {
  try {
    return action();
  } catch {
    return fallback;
  }
}

/** Merkt eine begonnene Anmeldung; `false`, wenn sie sich nicht merken lässt. */
export function markLoginStarted(store: KeyValueStore | undefined, now: number): boolean {
  return attempt(false, () => {
    if (!store) return false;
    store.setItem(LOGIN_ATTEMPT_KEY, String(now));
    return true;
  });
}

/** Läuft oder lief vor kurzer Zeit eine Anmeldung, ohne dass danach eine Sitzung zu sehen war? */
export function loginRecentlyStarted(store: KeyValueStore | undefined, now: number): boolean {
  return attempt(false, () => {
    const started = Number(store?.getItem(LOGIN_ATTEMPT_KEY));
    return Number.isFinite(started) && started > 0 && now - started < LOGIN_ATTEMPT_TTL_MS;
  });
}

export function clearLoginAttempt(store: KeyValueStore | undefined): void {
  attempt(undefined, () => store?.removeItem(LOGIN_ATTEMPT_KEY));
}

/** Merkt über die Weiterleitung hinweg, dass die Person „Abmelden“ gewählt hat. */
export function markSignedOut(store: KeyValueStore | undefined): void {
  attempt(undefined, () => store?.setItem(SIGNED_OUT_KEY, "1"));
}

/** Liest und löscht den Hinweis aus `markSignedOut`. */
export function consumeSignedOut(store: KeyValueStore | undefined): boolean {
  return attempt(false, () => {
    const marked = store?.getItem(SIGNED_OUT_KEY) === "1";
    store?.removeItem(SIGNED_OUT_KEY);
    return marked;
  });
}
