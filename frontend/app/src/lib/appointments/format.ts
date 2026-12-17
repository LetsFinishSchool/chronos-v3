import { language, t } from "#lib/i18n";
import type { Appointment } from "#lib/appointments/api";
import type { MessageKey } from "#lib/message-keys";

type Timing = Pick<Appointment, "starts_at" | "ends_at" | "starts_local" | "ends_local" | "time_zone">;

const MS_PER_DAY = 86_400_000;

function format(at: string, timeZone: string, options: Intl.DateTimeFormatOptions): string {
  return new Intl.DateTimeFormat(language(), { ...options, timeZone }).format(new Date(at));
}

const CLOCK: Intl.DateTimeFormatOptions = { hour: "2-digit", minute: "2-digit" };

// Der Tag in der Zeitzone des Termins steht schon im lokalen Zeitstempel; nur ein Vergleich der Datumsteile nötig.
function endsOnAnotherDay(timing: Timing): boolean {
  return timing.ends_local !== null && timing.ends_local.slice(0, 10) !== timing.starts_local.slice(0, 10);
}

/**
 * Zeit eines Termins in dessen Zeitzone und der Sprache der Oberfläche. Ein Zeitpunkt (Frist) steht allein,
 * ein Treffen als Bereich; endet es an einem anderen Tag, trägt das Ende den Tag (`withWeekdays`: beide Enden den Wochentag).
 */
export function timeText(timing: Timing, withWeekdays = false): string {
  const zone = timing.time_zone;
  const start = format(timing.starts_at, zone, CLOCK);
  if (timing.ends_at === null) return t("appointment-time-point", { time: start });
  const end = format(timing.ends_at, zone, CLOCK);
  if (!endsOnAnotherDay(timing)) return t("appointment-time-span", { start, end });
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

/** Datum für Hilfstechnik und Detail: „Montag, 14. Dezember“, bei mehreren Tagen als Bereich; das Jahr nur, wenn es nicht das laufende ist. */
export function dateText(timing: Timing, now: Date = new Date()): string {
  const zone = timing.time_zone;
  const year = localDay(timing.starts_at, zone).year === localDay(now, zone).year ? {} : { year: "numeric" as const };
  const options: Intl.DateTimeFormatOptions = { weekday: "long", day: "numeric", month: "long", ...year, timeZone: zone };
  const formatter = new Intl.DateTimeFormat(language(), options);
  const start = new Date(timing.starts_at);
  if (timing.ends_at === null || !endsOnAnotherDay(timing)) return formatter.format(start);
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

function localDay(at: Date | string, timeZone: string): { year: number; month: number; day: number } {
  const parts = new Intl.DateTimeFormat("en-CA", { timeZone, year: "numeric", month: "2-digit", day: "2-digit" }).formatToParts(new Date(at));
  const number = (type: string) => Number(parts.find((part) => part.type === type)!.value);
  return { year: number("year"), month: number("month"), day: number("day") };
}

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
 * „Letzte Woche“, „Vorletzte Woche“ und je Monat. Maßgeblich ist die Woche (Montag bis Sonntag) des Beginns in der Zeitzone des Termins.
 */
export function groupAppointments(items: readonly Appointment[], upcoming: boolean, now: Date = new Date()): Group<Appointment>[] {
  const groups: Group<Appointment>[] = [];
  for (const item of items) {
    const start = localDay(item.starts_at, item.time_zone);
    const today = localDay(now, item.time_zone);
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
    // Teams in verschiedenen Zeitzonen können eine Gruppe verschränken; ein Schlüssel kommt trotzdem nur einmal vor.
    const existing = groups.find((group) => group.key === key);
    if (existing) existing.items.push(item);
    else groups.push({ key, kind, label, items: [item] });
  }
  return groups;
}
