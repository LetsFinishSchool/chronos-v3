import { expect, type Locator, type Page, type Route } from "@playwright/test";

export const APPOINTMENT_CREATE = "**/api/v1/operations/appointment.create";
export const APPOINTMENT_LIST = "**/api/v1/operations/appointment.list";
export const TEAM_LIST = "**/api/v1/operations/team.list";

export function json(route: Route, body: unknown, status = 200) {
  return route.fulfill({ status, contentType: "application/json", body: JSON.stringify(body) });
}

/** Öffnet den Dialog über den Button der Terminliste. */
export async function openDialog(page: Page, name = "Termin anlegen"): Promise<Locator> {
  await page.goto("/termine");
  const trigger = page.getByRole("button", { name, exact: true });
  await expect(trigger).toBeEnabled();
  await trigger.click();
  const dialog = page.getByRole("dialog", { name });
  await expect(dialog).toBeVisible();
  return dialog;
}

/** Datum und Uhrzeit einer Gruppe („Beginn“, „Ende“, „Zeitpunkt“); `date` als `YYYY-MM-DD`, `time` als `HH:MM`. */
export async function fillWhen(dialog: Locator, group: string, date: string, time: string, labels = { date: "Datum", time: "Uhrzeit" }) {
  const box = dialog.getByRole("group", { name: group, exact: true });
  await box.getByLabel(labels.date, { exact: true }).fill(date);
  await box.getByLabel(labels.time, { exact: true }).fill(time);
}

/** Datum `days` Tage nach heute als `YYYY-MM-DD` (UTC-Datum genügt, die Tests meiden die Tagesgrenze). */
export function dateInDays(days: number): string {
  return new Date(Date.now() + days * 86_400_000).toISOString().slice(0, 10);
}
