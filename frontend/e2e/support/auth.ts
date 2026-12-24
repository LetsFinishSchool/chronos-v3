import type { Page } from "@playwright/test";

export const TEXTS = {
  "de-DE": {
    login: "Anmelden",
    relogin: "Erneut anmelden",
    logout: "Abmelden",
    account: "Konto",
    failed: "Die Anmeldung ist fehlgeschlagen. Bitte versuche es erneut.",
    denied: "Die Anmeldung wurde abgelehnt. Du hast keinen Zugang zu Chronos.",
    signedOut: "Du wurdest abgemeldet.",
    redirecting: "Weiterleitung zur Anmeldung …",
  },
  "en-GB": {
    login: "Sign in",
    relogin: "Sign in again",
    logout: "Sign out",
    account: "Account",
    failed: "Signing in failed. Please try again.",
    denied: "Sign-in was refused. You do not have access to Chronos.",
    signedOut: "You have been signed out.",
    redirecting: "Redirecting to sign-in …",
  },
} as const;

export type Locale = keyof typeof TEXTS;

/** Antwortet auf `GET /api/v1/session`; `state.authenticated` lässt sich im Test umstellen. */
export async function mockSession(page: Page, state: { authenticated: boolean }): Promise<void> {
  await page.route("**/api/v1/session", (route) => route.fulfill({ json: { authenticated: state.authenticated } }));
}

/**
 * Beantwortet `/auth/login` mit 204: Der Browser bleibt auf der Seite (ein 204 ersetzt das Dokument nicht),
 * die Oberfläche steht also weiter im Zustand „Weiterleitung“ und lässt sich prüfen. Eine angehaltene
 * Navigation würde Playwright-Aufrufe blockieren. Die Adressen der Aufrufe landen in `requests`.
 */
export async function stayOnPageAtLogin(page: Page): Promise<string[]> {
  const requests: string[] = [];
  await page.route(/\/auth\/login/, async (route) => {
    const url = new URL(route.request().url());
    requests.push(url.pathname + url.search);
    await route.fulfill({ status: 204 });
  });
  return requests;
}

/** Antwortet auf `GET /api/v1/instance`; `null` ist Produktion. */
export async function mockInstance(page: Page, label: "staging" | null, vapidPublicKey?: string): Promise<void> {
  await page.route("**/api/v1/instance", (route) => route.fulfill({ json: { label, ...(vapidPublicKey ? { vapidPublicKey } : {}) } }));
}
