import { call } from "@chronos/api";
import type { CallOptions } from "@chronos/api";

export type Channel = "push" | "email";

export type EventPreference = { event: string; push: boolean; email: boolean };

export async function listPreferences(options?: CallOptions): Promise<EventPreference[]> {
  const { events } = await call("notification_preference.list", {}, options);
  return events.map(({ event, push, email }) => ({ event, push, email }));
}

export type SetPreferenceResult = { kind: "saved" } | { kind: "failed" };

// Die Operation setzt den Wert, sie schaltet nicht um: Ein veralteter Stand ist deshalb kein Fehler.
export async function setPreference(event: string, channel: Channel, enabled: boolean, options?: CallOptions): Promise<SetPreferenceResult> {
  try {
    await call("notification_preference.set", { event, channel, enabled }, options);
    return { kind: "saved" };
  } catch {
    return { kind: "failed" };
  }
}

/** Schlüsselname der Beschriftung: Fluent-Namen kennen keinen Punkt, `appointment.created` wird `appointment-created`. */
export function kindKey(event: string): string {
  return `notification-kind-${event.replaceAll(".", "-")}`;
}

export function noChannelOn(preference: EventPreference): boolean {
  return !preference.push && !preference.email;
}
