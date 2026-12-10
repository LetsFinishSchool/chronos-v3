import {
  clearLoginAttempt,
  consumeSignedOut,
  loginRecentlyStarted,
  loginUrl,
  markLoginStarted,
  markSignedOut,
  returnPath,
  type KeyValueStore,
} from "#lib/auth";

/**
 * loading: Sitzung noch unbekannt; signed-out / signed-in: Ergebnis von `GET /api/v1/session`;
 * redirecting: Weiterleitung zur Anmeldung läuft; ended: Sitzung beendet (abgemeldet oder weiterhin 401 nach der Anmeldung).
 */
export type SessionStatus = "loading" | "signed-out" | "signed-in" | "redirecting" | "ended";

export interface SessionEnvironment {
  store: KeyValueStore | undefined;
  now: () => number;
  currentUrl: () => URL;
  navigate: (url: string) => void;
  fetchSession: () => Promise<{ authenticated: boolean }>;
  setStatus: (status: SessionStatus) => void;
  status: () => SessionStatus;
}

export function createSessionController(env: SessionEnvironment) {
  return {
    async load(): Promise<void> {
      let authenticated = false;
      try {
        authenticated = (await env.fetchSession()).authenticated;
      } catch {
        // Nicht erreichbar oder unlesbar: Ohne Sitzungsnachweis bleibt nur der abgemeldete Zustand.
      }
      // Der Hinweis gilt nur für die Rückkehr direkt nach dem Abmelden; ist die Abmeldung gescheitert, soll er nicht stehen bleiben.
      const signedOut = consumeSignedOut(env.store);
      // Ein Operationsaufruf der Seite kann vor der Antwort dieser Abfrage mit 401 geantwortet haben; dessen Zustand gilt.
      if (env.status() === "redirecting" || env.status() === "ended") return;
      if (authenticated) {
        clearLoginAttempt(env.store);
        env.setStatus("signed-in");
      } else {
        env.setStatus(signedOut ? "ended" : "signed-out");
      }
    },

    /** Die Person ruft die Anmeldung auf: Versuch merken, damit ein folgendes 401 keine zweite Weiterleitung auslöst. */
    startLogin(): void {
      markLoginStarted(env.store, env.now());
      env.setStatus("redirecting");
    },

    /** Die Person wählt „Abmelden“; der Server beendet die Sitzung und leitet zurück zur Startseite. */
    startLogout(): void {
      markSignedOut(env.store);
    },

    /**
     * Ein Operationsaufruf wurde mit `unauthenticated` beantwortet: genau eine Weiterleitung zur Anmeldung.
     * Kommt nach kurzer Zeit wieder ein 401 (Rückkehr von der Anmeldung ohne gültige Sitzung), oder lässt sich
     * der Versuch nicht merken, erscheint „Sitzung beendet“ statt einer Schleife.
     */
    unauthenticated(): void {
      const status = env.status();
      if (status === "redirecting" || status === "ended") return;
      const now = env.now();
      if (loginRecentlyStarted(env.store, now) || !markLoginStarted(env.store, now)) {
        clearLoginAttempt(env.store);
        env.setStatus("ended");
        return;
      }
      env.setStatus("redirecting");
      env.navigate(loginUrl(returnPath(env.currentUrl())));
    },
  };
}
