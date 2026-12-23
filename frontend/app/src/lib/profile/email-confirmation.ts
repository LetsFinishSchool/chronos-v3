import { ApiError, call } from "@chronos/api";
import type { CallOptions } from "@chronos/api";
import type { KeyValueStore } from "#lib/auth";

// Der Link aus der Mail trägt das Token im Fragment (`#token=…`), damit es nie an den Server geht. Über die Anmeldung
// (Keycloak und zurück) überlebt das Fragment nicht; das Token wartet deshalb in der Browsersitzung, nicht in einem Cookie.
const PENDING_KEY = "chronos.email-confirmation-token";

export function tokenFromHash(hash: string): string | undefined {
  const token = new URLSearchParams(hash.replace(/^#/, "")).get("token");
  return token ? token : undefined;
}

function attempt<T>(fallback: T, action: () => T): T {
  try {
    return action();
  } catch {
    return fallback;
  }
}

export function keepToken(store: KeyValueStore | undefined, token: string): void {
  attempt(undefined, () => store?.setItem(PENDING_KEY, token));
}

export function pendingToken(store: KeyValueStore | undefined): string | undefined {
  return attempt(undefined, () => store?.getItem(PENDING_KEY) || undefined);
}

export function dropToken(store: KeyValueStore | undefined): void {
  attempt(undefined, () => store?.removeItem(PENDING_KEY));
}

/** `invalid`: abgelaufen, benutzt, fremd oder unbekannt (die Seite sagt es bewusst nicht genauer); `failed`: später erneut versuchen. */
export type ConfirmResult = "confirmed" | "invalid" | "failed";

export async function confirmEmail(token: string, options?: CallOptions): Promise<ConfirmResult> {
  try {
    await call("person.confirm_email", { token }, options);
    return "confirmed";
  } catch (error) {
    if (error instanceof ApiError && (error.code === "not_found" || (error.code === "validation_error" && error.params.field === "token"))) {
      return "invalid";
    }
    return "failed";
  }
}
