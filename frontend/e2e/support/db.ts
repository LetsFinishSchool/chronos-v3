import { spawnSync } from "node:child_process";

/**
 * Fragt die Testdatenbank über `psql` ab (kein Datenbanktreiber im Frontend). Werte kommen als psql-Variablen
 * (`:'name'` im SQL) und nie als Text im SQL. Jede Zeile wird in ihre Spalten zerlegt.
 */
export function queryRows(sql: string, variables: Record<string, string> = {}): string[][] {
  const url = process.env.DATABASE_URL;
  if (!url) throw new Error("DATABASE_URL fehlt: Der Test prüft den Änderungsverlauf in der Datenbank.");
  const args = [url, "-X", "-q", "-v", "ON_ERROR_STOP=1", "-At", "-F", "|"];
  for (const [key, value] of Object.entries(variables)) args.push("-v", `${key}=${value}`);
  const result = spawnSync("psql", args, { input: sql, encoding: "utf8" });
  if (result.status !== 0) throw new Error(`psql ist fehlgeschlagen (${result.status}): ${result.stderr || result.error}`);
  return result.stdout
    .split("\n")
    .filter((line) => line !== "")
    .map((line) => line.split("|"));
}
