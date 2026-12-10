import type { APIRequestContext } from "@playwright/test";

/** Eindeutiger Name bis 32 Zeichen: Die Datenbank wächst mit jedem Lauf, gleiche Namen ließen Locator mehrdeutig werden. */
export function uniqueName(length = 12): string {
  const random = Math.random().toString(36).slice(2, 6);
  return `T${random}${Date.now().toString(36)}`.padEnd(length, "x").slice(0, length);
}

/** Legt ein Team über die HTTP-Schnittstelle an (Test-Principal). Schreibende Anfragen verlangen `Origin`. */
export async function createTeamViaApi(request: APIRequestContext, baseURL: string, name: string): Promise<{ id: string; name: string }> {
  const response = await request.post("/api/v1/operations/team.create", { data: { name }, headers: { origin: new URL(baseURL).origin } });
  if (!response.ok()) throw new Error(`team.create ${response.status()}: ${await response.text()}`);
  return response.json();
}
