export type WallClock = { year: number; month: number; day: number; hour: number; minute: number; second: number };

const formatters = new Map<string, Intl.DateTimeFormat>();

function wallFormatter(zone: string): Intl.DateTimeFormat {
  let formatter = formatters.get(zone);
  if (!formatter) {
    formatter = new Intl.DateTimeFormat("en-CA", {
      timeZone: zone,
      hourCycle: "h23",
      year: "numeric",
      month: "2-digit",
      day: "2-digit",
      hour: "2-digit",
      minute: "2-digit",
      second: "2-digit",
    });
    formatters.set(zone, formatter);
  }
  return formatter;
}

function isValidZone(zone: unknown): zone is string {
  if (typeof zone !== "string" || zone === "") return false;
  try {
    new Intl.DateTimeFormat(undefined, { timeZone: zone });
    return true;
  } catch {
    return false;
  }
}

/** Zone der Person ist die des Browsers (PO-Entscheidung 2026-12-17); `null`, wenn er keine gültige nennt. `UTC` ist gültig. */
export function personZone(): string | null {
  let zone: unknown;
  try {
    zone = new Intl.DateTimeFormat().resolvedOptions().timeZone;
  } catch {
    return null;
  }
  return isValidZone(zone) ? zone : null;
}

export function wallClock(at: Date | string | number, zone: string): WallClock {
  const parts = wallFormatter(zone).formatToParts(new Date(at));
  const number = (type: string) => Number(parts.find((part) => part.type === type)!.value);
  return { year: number("year"), month: number("month"), day: number("day"), hour: number("hour"), minute: number("minute"), second: number("second") };
}

function asUtc(clock: WallClock): number {
  return Date.UTC(clock.year, clock.month - 1, clock.day, clock.hour, clock.minute, clock.second);
}

/** Abstand der Zone zu UTC in Millisekunden zu diesem Zeitpunkt (Sommerzeit eingerechnet). */
export function offsetAt(at: Date | string | number, zone: string): number {
  const instant = new Date(at).getTime();
  return asUtc(wallClock(instant, zone)) - Math.floor(instant / 1000) * 1000;
}

export function sameDay(a: WallClock, b: WallClock): boolean {
  return a.year === b.year && a.month === b.month && a.day === b.day;
}

/**
 * Zeitpunkt zu einer Ortszeit (`YYYY-MM-DDTHH:MM[:SS]`) in der Zone. Bei der Umstellung auf Sommerzeit gibt es Ortszeiten, die
 * es nicht gibt; dann gilt die Zeit nach dem Sprung. Das ist nur für die Vorschau; maßgeblich rechnet der Server.
 */
export function instantFromLocal(local: string, zone: string): Date | undefined {
  const match = /^(\d{4})-(\d{2})-(\d{2})T(\d{2}):(\d{2})(?::(\d{2}))?$/.exec(local);
  if (!match) return undefined;
  const [year, month, day, hour, minute, second] = match.slice(1).map((part) => Number(part ?? 0));
  const naive = Date.UTC(year!, month! - 1, day!, hour!, minute!, second!);
  if (Number.isNaN(naive)) return undefined;
  let instant = naive - offsetAt(naive, zone);
  instant = naive - offsetAt(instant, zone);
  return new Date(instant);
}
