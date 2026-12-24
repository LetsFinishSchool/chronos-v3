import { call } from "@chronos/api";
import type { CallOptions } from "@chronos/api";
import { hasMessage, t } from "#lib/i18n";
import type { MessageKey } from "#lib/message-keys";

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

// Fluent-Namen kennen keinen Punkt: `appointment.created` wird `appointment-created`.
const kindKey = (event: string) => `notification-kind-${event.replaceAll(".", "-")}`;

/** Beschriftung und Satz zur Ereignisart; ohne Fluent-Eintrag steht der Ereignisname da, ohne Satz. */
export function kindText(event: string): { label: string; hint: string | undefined } {
  const key = kindKey(event);
  if (!hasMessage(key)) return { label: event, hint: undefined };
  const hint = `${key}-hint`;
  return { label: t(key as MessageKey), hint: hasMessage(hint) ? t(hint as MessageKey) : undefined };
}

export function noChannelOn(preference: EventPreference): boolean {
  return !preference.push && !preference.email;
}
