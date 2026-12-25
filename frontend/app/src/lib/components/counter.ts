// Ab diesem Anteil des Limits warnt der Zähler (Wireframe S105).
const WARN_SHARE = 0.9;

export type CounterLevel = "normal" | "warn" | "over";

/** Zählt Zeichen wie der Server (Unicode-Zeichen), nicht UTF-16-Einheiten. */
export function countChars(text: string): number {
  return [...text].length;
}

export function counterLevel(count: number, max: number): CounterLevel {
  if (count > max) return "over";
  return count >= max * WARN_SHARE ? "warn" : "normal";
}
