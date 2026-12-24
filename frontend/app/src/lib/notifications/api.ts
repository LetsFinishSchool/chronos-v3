import { ApiError, call } from "@chronos/api";
import type { CallOptions } from "@chronos/api";

export type Targets = { email: string | null; emailConfirmed: boolean; pushCount: number };

type TargetsResponse = { email: string | null; email_confirmed: boolean; push_count: number };

function targets(response: TargetsResponse): Targets {
  return { email: response.email, emailConfirmed: response.email_confirmed, pushCount: response.push_count };
}

export async function getTargets(options?: CallOptions): Promise<Targets> {
  return targets(await call("person.notification_targets", {}, options));
}

export type EmailError = "required" | "too-long" | "invalid";

export const EMAIL_MAX_CHARS = 254;

const EMAIL_REASONS = new Map<string, EmailError>([
  ["empty", "required"],
  ["too_long", "too-long"],
  ["invalid", "invalid"],
]);

function isValidation(error: unknown, field: string): error is ApiError {
  return error instanceof ApiError && error.code === "validation_error" && error.params.field === field;
}

/** Prüft wie der Server (`validate_email`), damit ein offensichtlicher Fehler keine Anfrage kostet. */
export function validateEmail(value: string): EmailError | undefined {
  const email = value.trim();
  if (email === "") return "required";
  if ([...email].length > EMAIL_MAX_CHARS) return "too-long";
  const parts = email.split("@");
  if (parts.length !== 2 || parts[0] === "" || parts[1] === "") return "invalid";
  return undefined;
}

export type SetEmailResult =
  | { kind: "saved"; targets: Targets }
  | { kind: "invalid"; error: EmailError }
  | { kind: "rate-limited" }
  | { kind: "failed" };

// `person.set_email` bestätigt die neue Adresse selbst per Mail; scheitert das am Mail-Limit, bleibt die alte Adresse (#329).
export async function setEmail(email: string, options?: CallOptions): Promise<SetEmailResult> {
  try {
    return { kind: "saved", targets: targets(await call("person.set_email", { email: email.trim() }, options)) };
  } catch (error) {
    if (isValidation(error, "email")) {
      if (error.params.reason === "rate_limited") return { kind: "rate-limited" };
      const reason = EMAIL_REASONS.get(error.params.reason ?? "");
      if (reason) return { kind: "invalid", error: reason };
    }
    return { kind: "failed" };
  }
}

export type ClearEmailResult = { kind: "cleared"; targets: Targets } | { kind: "failed" };

export async function clearEmail(options?: CallOptions): Promise<ClearEmailResult> {
  try {
    return { kind: "cleared", targets: targets(await call("person.clear_email", {}, options)) };
  } catch {
    return { kind: "failed" };
  }
}

export type ResendResult =
  | { kind: "sent"; targets: Targets }
  // Die Adresse wurde inzwischen bestätigt oder entfernt: Die Karte zeigt nach dem Neuladen den wahren Stand.
  | { kind: "outdated" }
  | { kind: "rate-limited" }
  | { kind: "failed" };

export async function resendConfirmation(options?: CallOptions): Promise<ResendResult> {
  try {
    return { kind: "sent", targets: targets(await call("person.request_email_confirmation", {}, options)) };
  } catch (error) {
    if (isValidation(error, "email")) {
      if (error.params.reason === "rate_limited") return { kind: "rate-limited" };
      if (error.params.reason === "missing" || error.params.reason === "already_confirmed") return { kind: "outdated" };
    }
    return { kind: "failed" };
  }
}

export type PushKeys = { endpoint: string; p256dh: string; auth: string };

export type AddSubscriptionResult = { kind: "added"; id: string } | { kind: "limit-reached" } | { kind: "failed" };

export async function addSubscription(keys: PushKeys, options?: CallOptions): Promise<AddSubscriptionResult> {
  try {
    const userAgent = typeof navigator === "undefined" ? undefined : navigator.userAgent;
    const { id } = await call("push_subscription.add", userAgent ? { ...keys, user_agent: userAgent } : keys, options);
    return { kind: "added", id };
  } catch (error) {
    if (isValidation(error, "endpoint") && error.params.reason === "limit_reached") return { kind: "limit-reached" };
    return { kind: "failed" };
  }
}

/** Die Abo-ID zum Endpunkt dieses Geräts, `null` wenn der Server das Abo nicht kennt. Fehler werden weitergereicht. */
export async function findSubscription(endpoint: string, options?: CallOptions): Promise<string | null> {
  const { id } = await call("push_subscription.find", { endpoint }, options);
  return id ?? null;
}

export type RemoveSubscriptionResult = { kind: "removed" } | { kind: "failed" };

// Kennt der Server das Abo nicht mehr (`not_found`), ist das Ziel erreicht.
export async function removeSubscription(id: string, options?: CallOptions): Promise<RemoveSubscriptionResult> {
  try {
    await call("push_subscription.remove", { id }, options);
    return { kind: "removed" };
  } catch (error) {
    if (error instanceof ApiError && error.code === "not_found") return { kind: "removed" };
    return { kind: "failed" };
  }
}
