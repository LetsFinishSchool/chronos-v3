import { language, t } from "#lib/i18n";
import { sameDay, wallClock } from "#lib/appointments/zone";
import { viewZone } from "#lib/appointments/format";
import type { MessageKey } from "#lib/message-keys";
import type { AppointmentDetail } from "#lib/appointments/api";
import type { Message } from "./api";

/** Zeit einer Nachricht in der Zone der Person: heute nur die Uhrzeit, früher Wochentag, Datum und Uhrzeit (Wireframe S73). */
export function messageTime(createdAt: string, timeZone: string, now: Date = new Date()): string {
  const zone = viewZone({ time_zone: timeZone });
  const clock: Intl.DateTimeFormatOptions = { hour: "2-digit", minute: "2-digit", timeZone: zone };
  if (sameDay(wallClock(createdAt, zone), wallClock(now, zone))) return new Intl.DateTimeFormat(language(), clock).format(new Date(createdAt));
  return new Intl.DateTimeFormat(language(), { weekday: "short", day: "numeric", month: "short", ...clock }).format(new Date(createdAt));
}

export type SystemIcon = "moved" | "place" | "cancelled" | "reinstated";

export type SystemLine = { text: string };

export type SystemView = { icon: SystemIcon; lines: SystemLine[] };

type Params = Record<string, unknown>;

const isRecord = (value: unknown): value is Params => typeof value === "object" && value !== null && !Array.isArray(value);
const str = (value: unknown): string | null => (typeof value === "string" && value !== "" ? value : null);

/** Zeit in der Zone des Termins mit Zonenname, wie es der Wireframe für Systemnachrichten verlangt. */
function appointmentTime(at: string, zone: string): string {
  return new Intl.DateTimeFormat(language(), { weekday: "short", day: "numeric", month: "short", hour: "2-digit", minute: "2-digit", timeZone: zone }).format(new Date(at));
}

function timeRange(startsAt: string, endsAt: string | null, zone: string): string {
  const start = appointmentTime(startsAt, zone);
  if (!endsAt) return start;
  const end = new Intl.DateTimeFormat(language(), { hour: "2-digit", minute: "2-digit", timeZone: zone }).format(new Date(endsAt));
  return `${start} – ${end}`;
}

function timeLine(time: Params): SystemLine | null {
  const zone = str(time.time_zone);
  const startsAt = str(time.starts_at);
  if (!zone || !startsAt) return null;
  const before = timeRange(str(time.previous_starts_at) ?? startsAt, str(time.previous_ends_at), zone);
  const after = timeRange(startsAt, str(time.ends_at), zone);
  return { text: t("messages-system-moved", { before, after, zone }) };
}

function placeLine(location: Params): SystemLine | null {
  const after = str(location.location);
  const before = str(location.previous_location);
  if (before && after) return { text: t("messages-system-place", { before, after }) };
  if (after) return { text: t("messages-system-place-new", { after }) };
  if (before) return { text: t("messages-system-place-removed", { before }) };
  return null;
}

/** Text und Symbol einer Systemnachricht aus `params`; `null`, wenn die Parameter keine bekannte Art beschreiben (die Zeile entfällt dann). */
export function systemView(message: Pick<Message, "params">): SystemView | null {
  const params = message.params;
  if (!isRecord(params)) return null;
  switch (params.type) {
    case "cancelled":
      return { icon: "cancelled", lines: [{ text: t("messages-system-cancelled") }] };
    case "reinstated":
      return { icon: "reinstated", lines: [{ text: t("messages-system-reinstated") }] };
    case "updated": {
      const time = isRecord(params.time) ? timeLine(params.time) : null;
      const place = isRecord(params.location) ? placeLine(params.location) : null;
      const lines = [time, place].filter((line): line is SystemLine => line !== null);
      return lines.length === 0 ? null : { icon: time ? "moved" : "place", lines };
    }
    default:
      return null;
  }
}

/** Fehlermeldung am Eingabefeld je Grund; `null` ohne Fehler. */
export function inputErrorKey(reason: "empty" | "too-long"): MessageKey {
  return reason === "empty" ? "message-input-error-empty" : "message-input-error-too-long";
}

/** Höchstzahl der Zeichen einer Nachricht (`validate_body` des Servers). */
export const BODY_MAX_CHARS = 2000;

/** Schreiben geht nur bei geplanten Terminen, die noch nicht vorbei sind; der Server prüft es beim Senden noch einmal. */
export function isLocked(appointment: Pick<AppointmentDetail, "status" | "starts_at" | "ends_at">, now: Date = new Date()): boolean {
  if (appointment.status === "cancelled") return true;
  return new Date(appointment.ends_at ?? appointment.starts_at) < now;
}
