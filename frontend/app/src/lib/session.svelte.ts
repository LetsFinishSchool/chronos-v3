import { getSession, setUnauthenticatedHandler } from "@chronos/api";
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

export const startLogin = controller.startLogin;
export const startLogout = controller.startLogout;

/** Einmal im Wurzel-Layout: fragt die Sitzung ab und leitet bei `unauthenticated` zur Anmeldung. Gibt die Abmeldung des Handlers zurück. */
export function initSession(): () => void {
  setUnauthenticatedHandler(controller.unauthenticated);
  void controller.load();
  return () => setUnauthenticatedHandler(undefined);
}
