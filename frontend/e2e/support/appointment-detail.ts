import { expect, type APIRequestContext, type Locator, type Page } from "@playwright/test";
import { createAppointmentViaApi, deleteAppointments } from "./appointments";
import { createTeamViaApi, uniqueName } from "./teams";

export const baseURL = "http://127.0.0.1:4318";
export const APPOINTMENT_UPDATE = "**/api/v1/operations/appointment.update";
export const APPOINTMENT_CANCEL = "**/api/v1/operations/appointment.cancel";
export const APPOINTMENT_REINSTATE = "**/api/v1/operations/appointment.reinstate";
export const APPOINTMENT_DELETE = "**/api/v1/operations/appointment.delete";

export type Fixture = { prefix: string; id: string; title: string; team: { id: string; name: string }; day: string };

/** Ein Termin „Mit Ende“ in einem frischen Team; `cleanup` räumt ihn auf. Namen sind eindeutig, die Datenbank wächst mit jedem Lauf. */
export async function createFixture(request: APIRequestContext, over: { kind?: "meeting" | "deadline"; title?: string; location?: string; days?: number } = {}): Promise<Fixture & { cleanup: () => void }> {
  const prefix = `Te${uniqueName(6)}`;
  const title = `${prefix} ${over.title ?? "Leiterrunde"}`;
  const team = await createTeamViaApi(request, baseURL, uniqueName());
  const day = new Date(Date.now() + (over.days ?? 5) * 86_400_000).toISOString().slice(0, 10);
  const meeting = (over.kind ?? "meeting") === "meeting";
  const { id } = await createAppointmentViaApi(request, baseURL, {
    team_id: team.id,
    title,
    kind: meeting ? "meeting" : "deadline",
    starts_local: `${day}T19:00:00`,
    ...(meeting ? { ends_local: `${day}T21:00:00` } : {}),
    location: over.location ?? "Gemeindehaus",
    description: "Rückblick und Planung.",
  });
  return { prefix, id, title, team, day, cleanup: () => deleteAppointments(prefix) };
}

export async function openDetail(page: Page, fixture: Pick<Fixture, "id" | "title">): Promise<void> {
  await page.goto(`/termine/${fixture.id}`);
  await expect(page.getByRole("heading", { level: 1, name: fixture.title })).toBeVisible();
}

export const editButton = (page: Page, title: string): Locator => page.getByRole("button", { name: `Termin „${title}“ bearbeiten` });
export const moreButton = (page: Page, title: string): Locator => page.getByRole("button", { name: `Weitere Aktionen für Termin „${title}“` });

/** Öffnet den Bearbeiten-Dialog und wartet, bis der Termin geladen ist. */
export async function openEdit(page: Page, title: string): Promise<Locator> {
  await editButton(page, title).click();
  const dialog = page.getByRole("dialog", { name: "Termin bearbeiten" });
  await expect(dialog.getByRole("textbox", { name: "Titel" })).toBeVisible();
  return dialog;
}

/** Öffnet das Menü und wählt „Entfallen lassen“. */
export async function openCancel(page: Page, title: string): Promise<Locator> {
  await moreButton(page, title).click();
  await page.getByRole("menuitem", { name: /^Entfallen lassen/ }).click();
  const dialog = page.getByRole("dialog", { name: `Termin „${title}“ entfallen lassen?` });
  await expect(dialog).toBeVisible();
  return dialog;
}

/** Öffnet das Menü und wählt „Löschen“. */
export async function openDelete(page: Page, title: string): Promise<Locator> {
  await moreButton(page, title).click();
  await page.getByRole("menuitem", { name: /^Löschen/ }).click();
  const dialog = page.getByRole("dialog", { name: `Termin „${title}“ löschen?` });
  await expect(dialog).toBeVisible();
  return dialog;
}

/** Öffnet das Menü eines entfallenden Termins und wählt „Wieder stattfinden lassen“. */
export async function openReinstate(page: Page, title: string): Promise<Locator> {
  await moreButton(page, title).click();
  await page.getByRole("menuitem", { name: /^Wieder stattfinden lassen/ }).click();
  const dialog = page.getByRole("dialog", { name: `Soll „${title}“ wieder stattfinden?` });
  await expect(dialog).toBeVisible();
  return dialog;
}
