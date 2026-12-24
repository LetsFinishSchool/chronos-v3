import { getSession, setUnauthenticatedHandler } from "@chronos/api";
import { loginUrl, returnPath } from "#lib/auth";
import { createSessionController, type SessionStatus } from "#lib/session-controller";

export type { SessionStatus };

export const session = $state<{ status: SessionStatus }>({ status: "loading" });

// Der Speicher kann fehlen oder beim Zugriff werfen; die Logik in auth.ts fängt das ab.
function browserStore(): Storage | undefined {
  try {
    return window.sessionStorage;
  } catch {
    return undefined;
  }
}

const controller = createSessionController({
  get store() {
    return browserStore();
  },
  now: () => Date.now(),
  currentUrl: () => new URL(window.location.href),
  navigate: (url) => window.location.assign(url),
  fetchSession: () => getSession(),
  setStatus: (status) => {
    session.status = status;
  },
  status: () => session.status,
});

export const startLogout = controller.startLogout;

export function loginHref(): string {
  return loginUrl(returnPath(new URL(window.location.href)));
}

/** Für Seiten, die ohne Sitzung nichts zeigen können: sofort zur Anmeldung, Rückkehr auf dieselbe Seite. */
export function redirectToLogin(): void {
  const target = loginHref();
  controller.startLogin();
  window.location.assign(target);
}

/**
 * Für den Link „Anmelden“: Beim einfachen Klick zeigt die Oberfläche „Weiterleitung …“, bis die Anmeldeseite kommt.
 * Der Zustand wechselt erst nach dem Klick, denn ein Link, der noch im Klick aus dem Dokument verschwindet, löst
 * die Navigation nicht in jedem Browser aus.
 */
export function handleLoginClick(event: MouseEvent): void {
  const plain = event.button === 0 && !event.ctrlKey && !event.metaKey && !event.shiftKey && !event.altKey;
  if (plain) setTimeout(controller.startLogin, 0);
}

/** Einmal im Wurzel-Layout: fragt die Sitzung ab und leitet bei `unauthenticated` zur Anmeldung. Gibt die Abmeldung des Handlers zurück. */
export function initSession(): () => void {
  setUnauthenticatedHandler(controller.unauthenticated);
  void controller.load();
  // Aus dem Seitencache (Zurück-Taste) kommt die Seite mit dem alten Zustand, etwa „Weiterleitung“, ohne dass etwas neu lädt.
  const restore = (event: PageTransitionEvent) => {
    if (!event.persisted) return;
    session.status = "loading";
    void controller.load();
  };
  window.addEventListener("pageshow", restore);
  return () => {
    setUnauthenticatedHandler(undefined);
    window.removeEventListener("pageshow", restore);
  };
}
