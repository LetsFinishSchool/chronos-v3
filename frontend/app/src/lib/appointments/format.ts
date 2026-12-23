import { language, t } from "#lib/i18n";
import type { Appointment } from "#lib/appointments/api";
import type { MessageKey } from "#lib/message-keys";
import { offsetAt, personZone, sameDay, wallClock } from "./zone";

type Timing = Pick<Appointment, "starts_at" | "ends_at" | "time_zone">;

const MS_PER_DAY = 86_400_000;

function format(at: string, timeZone: string, options: Intl.DateTimeFormatOptions): string {
  return new Intl.DateTimeFormat(language(), { ...options, timeZone }).format(new Date(at));
}

const CLOCK: Intl.DateTimeFormatOptions = { hour: "2-digit", minute: "2-digit" };

/** Zone, in der Zeiten und Tage erscheinen: die der Person, ohne sie die des Termins (dann steht sie an jeder Zeit). */
export function viewZone(timing: Pick<Timing, "time_zone">): string {
  return personZone() ?? timing.time_zone;
}

function endsOnAnotherDay(timing: Timing, zone: string): boolean {
  return timing.ends_at !== null && !sameDay(wallClock(timing.starts_at, zone), wallClock(timing.ends_at, zone));
}

/** Eine Zeit in einer Zone: ein Zeitpunkt (Frist) steht allein, ein Treffen als Bereich; endet es an einem anderen Tag, trägt das Ende den Tag (`withWeekdays`: beide Enden den Wochentag). */
function rangeText(timing: Timing, zone: string, withWeekdays: boolean): string {
  const start = format(timing.starts_at, zone, CLOCK);
  if (timing.ends_at === null) return t("appointment-time-point", { time: start });
  const end = format(timing.ends_at, zone, CLOCK);
  if (!endsOnAnotherDay(timing, zone)) return t("appointment-time-span", { start, end });
  if (withWeekdays) {
    const weekday: Intl.DateTimeFormatOptions = { weekday: "short" };
    return t("appointment-time-span-weekdays", {
      startDay: format(timing.starts_at, zone, weekday),
      start,
      endDay: format(timing.ends_at, zone, weekday),
      end,
    });
  }
  return t("appointment-time-span-days", { start, endDate: format(timing.ends_at, zone, { weekday: "short", day: "numeric", month: "numeric" }), end });
}

const SHORT_DATE: Intl.DateTimeFormatOptions = { weekday: "short", day: "numeric", month: "numeric" };
const LONG_DATE: Intl.DateTimeFormatOptions = { weekday: "long", day: "numeric", month: "long" };

function datedRange(timing: Timing, zone: string, long: boolean): string {
  const date = format(timing.starts_at, zone, long ? LONG_DATE : SHORT_DATE);
  return t("appointment-time-dated", { date, time: rangeText(timing, zone, long) });
}

// Maßgeblich ist der Abstand zu UTC zu jedem Zeitpunkt, nicht der Name der Zone: Europe/Berlin und Africa/Tunis stimmen im Winter überein, im Sommer nicht.
function differsFrom(timing: Timing, zone: string): boolean {
  const instants = timing.ends_at === null ? [timing.starts_at] : [timing.starts_at, timing.ends_at];
  return instants.some((at) => offsetAt(at, zone) !== offsetAt(at, timing.time_zone));
}

export type TimeLines = {
  /** Zeit in der Zone der Person; ohne bekannte Zone die des Termins samt Zonenname. */
  time: string;
  /** Zeit in der Zone des Termins, nur wenn sie von der der Person abweicht; der Tag steht dabei, wenn er ein anderer ist. */
  inAppointmentZone?: string;
};

/** Zeit eines Termins in der Zone der Person und der Sprache der Oberfläche; `detail` nennt Wochentage und Tage ausführlicher. */
export function timeLines(timing: Timing, detail = false): TimeLines {
  const own = timing.time_zone;
  const zone = personZone();
  if (zone === null) return { time: t("appointment-time-in-zone", { time: rangeText(timing, own, detail), zone: own }) };
  const time = rangeText(timing, zone, detail);
  if (!differsFrom(timing, zone)) return { time };
  const otherDay = !sameDay(wallClock(timing.starts_at, zone), wallClock(timing.starts_at, own));
  return { time, inAppointmentZone: t("appointment-time-in-zone", { time: otherDay ? datedRange(timing, own, detail) : rangeText(timing, own, detail), zone: own }) };
}

/** Vorschau im Dialog: Beginn und Ende, wie sie in der Zone der Person liegen; leer, wenn kein Unterschied zu zeigen ist. */
export function personPreview(timing: Timing): string | undefined {
  const zone = personZone();
  if (zone === null || !differsFrom(timing, zone)) return undefined;
  return t("appointment-zone-preview", { time: datedRange(timing, zone, false), zone });
}

/** Datum für Hilfstechnik und Detail: „Montag, 14. Dezember“, bei mehreren Tagen als Bereich; das Jahr nur, wenn es nicht das laufende ist. */
export function dateText(timing: Timing, now: Date = new Date()): string {
  const zone = viewZone(timing);
  const year = wallClock(timing.starts_at, zone).year === wallClock(now, zone).year ? {} : { year: "numeric" as const };
  const options: Intl.DateTimeFormatOptions = { weekday: "long", day: "numeric", month: "long", ...year, timeZone: zone };
  const formatter = new Intl.DateTimeFormat(language(), options);
  const start = new Date(timing.starts_at);
  if (timing.ends_at === null || !endsOnAnotherDay(timing, zone)) return formatter.format(start);
  // Intl setzt schmale Leerzeichen um den Strich; gewöhnliche Leerzeichen halten Anzeige und Suche einheitlich.
  return formatter.formatRange(start, new Date(timing.ends_at)).replaceAll("\u2009", " ");
}

export type GroupKind = "this-week" | "next-week" | "last-week" | "week-before" | "month";

const GROUP_LABELS: Record<Exclude<GroupKind, "month">, MessageKey> = {
  "this-week": "appointments-group-this-week",
  "next-week": "appointments-group-next-week",
  "last-week": "appointments-group-last-week",
  "week-before": "appointments-group-week-before",
};
export type Group<T> = { key: string; kind: GroupKind; label: string; items: T[] };

/** Tag der Montagswoche als fortlaufende Zahl (Tage seit 1970 des Montags), unabhängig von der Zeitzone des Rechners. */
function weekNumber({ year, month, day }: { year: number; month: number; day: number }): number {
  const days = Date.UTC(year, month - 1, day) / MS_PER_DAY;
  const weekday = (new Date(Date.UTC(year, month - 1, day)).getUTCDay() + 6) % 7;
  return (days - weekday) / 7;
}

export function monthLabel(year: number, month: number, showYear: boolean): string {
  return new Intl.DateTimeFormat(language(), { month: "long", ...(showYear ? { year: "numeric" } : {}), timeZone: "UTC" }).format(Date.UTC(year, month - 1, 1));
}

/**
 * Gruppiert die bereits sortierte Liste: kommende in „Diese Woche“, „Nächste Woche“ und je Monat, vergangene in
 * „Letzte Woche“, „Vorletzte Woche“ und je Monat. Maßgeblich ist die Woche (Montag bis Sonntag) des Beginns in der Zone der Person.
 */
export function groupAppointments(items: readonly Appointment[], upcoming: boolean, now: Date = new Date()): Group<Appointment>[] {
  const groups: Group<Appointment>[] = [];
  for (const item of items) {
    const zone = viewZone(item);
    const start = wallClock(item.starts_at, zone);
    const today = wallClock(now, zone);
    const offset = weekNumber(start) - weekNumber(today);
    let kind: GroupKind = "month";
    if (upcoming && offset <= 0) kind = "this-week";
    else if (upcoming && offset === 1) kind = "next-week";
    else if (!upcoming && offset >= 0) kind = "this-week";
    else if (!upcoming && offset === -1) kind = "last-week";
    else if (!upcoming && offset === -2) kind = "week-before";

    const key = kind === "month" ? `month-${start.year}-${start.month}` : kind;
    const label =
      kind === "month"
        ? monthLabel(start.year, start.month, start.year !== today.year)
        : t(GROUP_LABELS[kind]);
    // Ohne bekannte Zone der Person gilt die des Termins; Teams in verschiedenen Zeitzonen können eine Gruppe verschränken; ein Schlüssel kommt trotzdem nur einmal vor.
    const existing = groups.find((group) => group.key === key);
    if (existing) existing.items.push(item);
    else groups.push({ key, kind, label, items: [item] });
  }
  return groups;
}

/** Der Termin für „Als Nächstes“: der erste kommende, der nicht abgesagt ist (die Liste ist nach Beginn geordnet). */
export function nextAppointment<T extends Pick<Appointment, "status">>(upcoming: readonly T[]): T | undefined {
  return upcoming.find((appointment) => appointment.status !== "cancelled");
}
