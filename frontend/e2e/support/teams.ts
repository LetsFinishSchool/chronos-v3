import type { APIRequestContext, Page } from "@playwright/test";

/** Eindeutiger Name bis 32 Zeichen: Die Datenbank wächst mit jedem Lauf, gleiche Namen ließen Locator mehrdeutig werden. */
export function uniqueName(length = 12): string {
  const random = Math.random().toString(36).slice(2, 6);
  return `T${random}${Date.now().toString(36)}`.padEnd(length, "x").slice(0, length);
}

/** Legt ein Team über die HTTP-Schnittstelle an (Test-Principal), mit `parentId` als Unter-Team. Schreibende Anfragen verlangen `Origin`. */
export async function createTeamViaApi(request: APIRequestContext, baseURL: string, name: string, parentId?: string): Promise<{ id: string; name: string }> {
  const data = parentId ? { name, parent_team_id: parentId } : { name };
  const response = await request.post("/api/v1/operations/team.create", { data, headers: { origin: new URL(baseURL).origin } });
  if (!response.ok()) throw new Error(`team.create ${response.status()}: ${await response.text()}`);
  return response.json();
}

export type TeamEntry = { id: string; name: string; parent_team_id: string | null; member: boolean };

/** Eintrag der Antwort von `team.list` für Mocks; die Kennung folgt aus der Nummer. */
export function entry(number: number, name: string, parent: number | null = null, member = true): TeamEntry {
  const id = (n: number) => `0190a1b2-0000-7000-8000-${String(n).padStart(12, "0")}`;
  return { id: id(number), name, parent_team_id: parent === null ? null : id(parent), member };
}

/** Eine Kette aus `levels` Teams, jedes Unter-Team des vorigen (Ebene 0 ist die Wurzel). */
export function chain(levels: number, name = (level: number) => `Ebene ${level}`): TeamEntry[] {
  return Array.from({ length: levels }, (_, level) => entry(100 + level, name(level), level === 0 ? null : 99 + level));
}

/** Die Zeilen des Baums in Dokumentreihenfolge mit Verschachtelungstiefe, Name, Kennzeichnung und Umbenennen-Aktion. */
export async function treeOutline(page: Page): Promise<{ depth: number; name: string; notMember: boolean; canRename: boolean }[]> {
  return page.evaluate(() =>
    [...document.querySelectorAll("main li")].map((item) => {
      const row = item.firstElementChild as HTMLElement;
      let depth = 0;
      for (let up = item.parentElement?.closest("li"); up; up = up.parentElement?.closest("li")) depth += 1;
      return {
        depth,
        name: row.querySelector(".name")!.textContent!.trim(),
        notMember: /Nicht Mitglied|Not a member/.test(row.textContent!),
        canRename: row.querySelector("[data-rename-team]") !== null,
      };
    }),
  );
}
