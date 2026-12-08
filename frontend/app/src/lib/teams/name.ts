/** Spiegel von `TEAM_NAME_MAX_CHARS` im Server (Entscheidung Product Owner, #93); verbindlich bleibt die Prüfung des Servers. */
export const TEAM_NAME_MAX_CHARS = 32;

export type NameError = "required" | "too-long";

/** Zählt Unicode-Zeichen wie der Server (`maxlength` zählt UTF-16-Einheiten und ist nur Komfort). */
export function validateTeamName(raw: string): NameError | undefined {
  const length = [...raw.trim()].length;
  if (length === 0) return "required";
  if (length > TEAM_NAME_MAX_CHARS) return "too-long";
  return undefined;
}
