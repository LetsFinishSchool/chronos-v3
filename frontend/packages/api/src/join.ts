import { ApiError, call, type CallOptions } from "./client.js";
import { getSession } from "./session.js";

/** Seite, zu der die Anmeldung zurückkehrt; das Fragment mit dem Token geht auf dem Umweg verloren. */
export const JOIN_PATH = "/beitreten";

const STASH_KEY = "chronos.join-token";

/** So lange darf ein Token auf die Rückkehr von der Anmeldung warten; danach gilt er als Abbruch. */
export const JOIN_STASH_MAX_AGE_MS = 15 * 60 * 1000;

/** Der Teil von `Storage`, den der Umweg-Speicher braucht. */
export interface StashStore {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
}

export interface JoinStash {
  /** Legt das Token ab, bevor der Browser zur Anmeldung wechselt. */
  keep(token: string): void;
  /** Gibt das abgelegte Token zurück und löscht es dabei; ein abgelaufenes Token gibt es nicht zurück. */
  take(): string | undefined;
  /** Löscht ein abgelegtes Token. */
  drop(): void;
}

function attempt<T>(fallback: T, action: () => T): T {
  try {
    return action();
  } catch {
    return fallback;
  }
}

/**
 * Speicher für den Anmelde-Umweg: Das Token steht nur in der Browsersitzung (`sessionStorage`),
 * und nur zwischen „Mit Konto beitreten“ und der Rückkehr. `take` löscht es sofort, damit es
 * danach nirgends im Browser liegt, auch wenn der Beitritt scheitert. Ohne Speicher (privater
 * Modus, gesperrt) bleibt der Beitritt mit Konto möglich, nur der Umweg verliert das Token.
 */
export function createJoinStash(store: StashStore | undefined, now: () => number = Date.now): JoinStash {
  return {
    keep(token) {
      attempt(undefined, () => store?.setItem(STASH_KEY, JSON.stringify({ token, at: now() })));
    },
    take() {
      return attempt<string | undefined>(undefined, () => {
        const raw = store?.getItem(STASH_KEY);
        store?.removeItem(STASH_KEY);
        if (!raw) return undefined;
        const value: unknown = JSON.parse(raw);
        if (typeof value !== "object" || value === null) return undefined;
        const { token, at } = value as { token?: unknown; at?: unknown };
        if (typeof token !== "string" || token === "" || typeof at !== "number") return undefined;
        const age = now() - at;
        return age < 0 || age > JOIN_STASH_MAX_AGE_MS ? undefined : token;
      });
    },
    drop() {
      attempt(undefined, () => store?.removeItem(STASH_KEY));
    },
  };
}

export type JoinAccount = { signedIn: false } | { signedIn: true; name: string | null };

export interface JoinPreview {
  teamName: string;
  guestsOnly: boolean;
}

export interface JoinResult {
  teamId: string;
  /** `false`: Die Person war schon Mitglied, nichts hat sich geändert. */
  joined: boolean;
}

/** Wie die Beitrittsseite einen Fehler zeigt. */
export type JoinFailure = "invalid_link" | "guests_only" | "signed_out" | "unavailable";

export interface JoinClient {
  /** Ob eine Sitzung besteht, und mit welchem Namen; ein Fehler gilt als „nicht angemeldet“, damit der Gast-Weg offen bleibt. */
  account(): Promise<JoinAccount>;
  preview(token: string): Promise<JoinPreview>;
  redeem(token: string): Promise<JoinResult>;
}

export function joinFailure(error: unknown): JoinFailure {
  if (error instanceof ApiError) {
    if (error.code === "not_found") return "invalid_link";
    if (error.code === "unauthenticated") return "signed_out";
    if (error.code === "validation_error" && error.params.field === "token" && error.params.reason === "guests_only") {
      return "guests_only";
    }
  }
  return "unavailable";
}

export function createJoinClient(options: CallOptions = {}): JoinClient {
  return {
    async account() {
      try {
        if (!(await getSession(options)).authenticated) return { signedIn: false };
        const profile = await call("person.get_profile", {}, options);
        return { signedIn: true, name: profile.display_name };
      } catch {
        return { signedIn: false };
      }
    },
    async preview(token) {
      const result = await call("team_link.preview", { token }, options);
      return { teamName: result.team_name, guestsOnly: result.guests_only };
    },
    async redeem(token) {
      const result = await call("team_link.redeem", { token }, options);
      return { teamId: result.team_id, joined: result.joined };
    },
  };
}
