import { expect, test } from "@playwright/test";
import { cancelAppointmentViaApi, insertAppointment, insertTeam, reinstateAppointmentViaApi } from "./support/appointments";
import { APPOINTMENT_REINSTATE, baseURL, createFixture, editButton, moreButton, openCancel, openDelete, openDetail, openEdit, openReinstate } from "./support/appointment-detail";
import { json } from "./support/appointment-form";
import { queryRows } from "./support/db";
import { uniqueName } from "./support/teams";

const status = (id: string) => queryRows("SELECT status FROM appointment WHERE id = :'id'", { id })[0]![0];

test.describe("Wieder stattfinden lassen", () => {
  test("Menü und Dialog: Fokus auf der Haupt-Aktion, danach Detail und Liste ohne „Entfällt“, Statusmeldung, Menü des geplanten Termins", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      await cancelAppointmentViaApi(request, baseURL, fixture.id);
      await openDetail(page, fixture);
      await expect(page.getByText("Du kannst ihn wieder stattfinden lassen.")).toBeVisible();
      const dialog = await openReinstate(page, fixture.title);
      await expect(dialog.getByRole("button", { name: "Wieder stattfinden lassen" })).toBeFocused();
      await expect(dialog.getByText("Das ist etwas anderes als Entfallen lassen und Löschen")).toBeVisible();
      await dialog.getByRole("button", { name: "Wieder stattfinden lassen" }).click();

      await expect(page.getByRole("dialog")).toHaveCount(0);
      await expect(page.getByRole("status").filter({ hasText: `Termin „${fixture.title}“ findet wieder statt.` })).toBeVisible();
      await expect(page.getByText("Dieser Termin entfällt.")).toHaveCount(0);
      await expect(editButton(page, fixture.title)).toBeVisible();
      await expect(moreButton(page, fixture.title)).toBeFocused();
      expect(status(fixture.id)).toBe("planned");

      await moreButton(page, fixture.title).click();
      await expect(page.getByRole("menuitem", { name: /^Entfallen lassen/ })).toBeVisible();
      await expect(page.getByRole("menuitem", { name: /^Löschen/ })).toBeVisible();
      await expect(page.getByRole("menuitem", { name: /^Wieder stattfinden lassen/ })).toHaveCount(0);
      await page.keyboard.press("Escape");

      await page.goto("/termine");
      const row = page.locator("main a[href^='/termine/']").filter({ hasText: fixture.title });
      await expect(row).toBeVisible();
      await expect(row.getByText("Entfällt")).toHaveCount(0);
    } finally {
      fixture.cleanup();
    }
  });

  test("danach lässt sich der Termin wieder bearbeiten, entfallen lassen und löschen", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      await cancelAppointmentViaApi(request, baseURL, fixture.id);
      await openDetail(page, fixture);
      await (await openReinstate(page, fixture.title)).getByRole("button", { name: "Wieder stattfinden lassen" }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);

      const edit = await openEdit(page, fixture.title);
      await edit.getByRole("textbox", { name: "Ort (optional)" }).fill("Pfarrsaal");
      await edit.getByRole("button", { name: "Speichern" }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);
      expect(queryRows("SELECT location FROM appointment WHERE id = :'id'", { id: fixture.id })).toEqual([["Pfarrsaal"]]);

      await (await openCancel(page, fixture.title)).getByRole("button", { name: "Termin entfallen lassen" }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);
      expect(status(fixture.id)).toBe("cancelled");

      await (await openReinstate(page, fixture.title)).getByRole("button", { name: "Wieder stattfinden lassen" }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);
      await (await openDelete(page, fixture.title)).getByRole("button", { name: "Termin löschen" }).click();
      await expect(page.getByRole("status").filter({ hasText: "Termin gelöscht" })).toBeVisible();
    } finally {
      fixture.cleanup();
    }
  });

  test("Abbrechen und Escape ändern nichts, der Fokus kehrt zum Menü-Knopf zurück", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      await cancelAppointmentViaApi(request, baseURL, fixture.id);
      await openDetail(page, fixture);
      let dialog = await openReinstate(page, fixture.title);
      await dialog.getByRole("button", { name: "Abbrechen" }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);
      await expect(moreButton(page, fixture.title)).toBeFocused();

      dialog = await openReinstate(page, fixture.title);
      await page.keyboard.press("Escape");
      await expect(page.getByRole("dialog")).toHaveCount(0);

      expect(status(fixture.id)).toBe("cancelled");
      await expect(page.getByText("Dieser Termin entfällt.")).toBeVisible();
    } finally {
      fixture.cleanup();
    }
  });

  test("Menü per Tastatur: Pfeiltasten wechseln, Escape schließt und gibt den Fokus zurück", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      await cancelAppointmentViaApi(request, baseURL, fixture.id);
      await openDetail(page, fixture);
      const more = moreButton(page, fixture.title);
      await more.focus();
      await page.keyboard.press("Enter");
      await expect(page.getByRole("menuitem", { name: /^Wieder stattfinden lassen/ })).toBeFocused();
      await page.keyboard.press("ArrowDown");
      await expect(page.getByRole("menuitem", { name: /^Löschen/ })).toBeFocused();
      await page.keyboard.press("ArrowUp");
      await expect(page.getByRole("menuitem", { name: /^Wieder stattfinden lassen/ })).toBeFocused();
      await page.keyboard.press("Escape");
      await expect(page.getByRole("menu")).toHaveCount(0);
      await expect(more).toBeFocused();
    } finally {
      fixture.cleanup();
    }
  });

  test("Serverfehler: Meldung im Dialog, er bleibt offen, ein zweiter Versuch gelingt", async ({ page, request }) => {
    const fixture = await createFixture(request);
    let fail = true;
    await page.route(APPOINTMENT_REINSTATE, (route) => (fail ? json(route, { code: "internal", params: {} }, 500) : route.continue()));
    try {
      await cancelAppointmentViaApi(request, baseURL, fixture.id);
      await openDetail(page, fixture);
      const dialog = await openReinstate(page, fixture.title);
      await dialog.getByRole("button", { name: "Wieder stattfinden lassen" }).click();
      const alert = dialog.getByRole("alert");
      await expect(alert).toContainText("Die Änderung konnte nicht gespeichert werden. Bitte erneut versuchen.");
      await expect(alert).toBeFocused();
      await expect(dialog.getByRole("button", { name: "Wieder stattfinden lassen" })).toBeEnabled();
      expect(status(fixture.id)).toBe("cancelled");

      fail = false;
      await dialog.getByRole("button", { name: "Wieder stattfinden lassen" }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);
      expect(status(fixture.id)).toBe("planned");
    } finally {
      fixture.cleanup();
    }
  });

  test("Termin inzwischen gelöscht: Warnung „nicht mehr verfügbar“, nur „Schließen“", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      await cancelAppointmentViaApi(request, baseURL, fixture.id);
      await openDetail(page, fixture);
      const dialog = await openReinstate(page, fixture.title);
      queryRows("UPDATE appointment SET deleted_at = now(), deletion_group_id = gen_random_uuid() WHERE id = :'id'", { id: fixture.id });
      await dialog.getByRole("button", { name: "Wieder stattfinden lassen" }).click();
      await expect(dialog.getByText("Dieser Termin ist nicht mehr verfügbar.")).toBeVisible();
      await expect(dialog.getByRole("button", { name: "Wieder stattfinden lassen" })).toHaveCount(0);
      await expect(dialog.getByRole("button", { name: "Schließen" }).last()).toBeFocused();
    } finally {
      fixture.cleanup();
    }
  });

  test("Server meldet not_found beim Zurücknehmen: ebenfalls „nicht mehr verfügbar“", async ({ page, request }) => {
    const fixture = await createFixture(request);
    await page.route(APPOINTMENT_REINSTATE, (route) => json(route, { code: "not_found", params: {} }, 404));
    try {
      await cancelAppointmentViaApi(request, baseURL, fixture.id);
      await openDetail(page, fixture);
      const dialog = await openReinstate(page, fixture.title);
      await dialog.getByRole("button", { name: "Wieder stattfinden lassen" }).click();
      await expect(dialog.getByText("Dieser Termin ist nicht mehr verfügbar.")).toBeVisible();
    } finally {
      fixture.cleanup();
    }
  });

  test("Termin inzwischen schon geplant: Info im Dialog, die Seite lädt neu, es wird nichts zurückgenommen", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      await cancelAppointmentViaApi(request, baseURL, fixture.id);
      await openDetail(page, fixture);
      const dialog = await openReinstate(page, fixture.title);
      await reinstateAppointmentViaApi(request, baseURL, fixture.id);
      await dialog.getByRole("button", { name: "Wieder stattfinden lassen" }).click();
      await expect(dialog.getByText("Dieser Termin ist inzwischen wieder geplant. Die Seite wurde neu geladen.")).toBeVisible();
      await expect(dialog.getByRole("button", { name: "Schließen" }).last()).toBeFocused();
      await dialog.getByRole("button", { name: "Schließen" }).last().click();
      await expect(page.getByRole("dialog")).toHaveCount(0);
      await expect(page.getByText("Dieser Termin entfällt.")).toHaveCount(0);
      await expect(editButton(page, fixture.title)).toBeVisible();
      expect(queryRows("SELECT count(*) FROM history WHERE object_id = :'id' AND action = 'appointment.reinstate'", { id: fixture.id })).toEqual([["1"]]);
    } finally {
      fixture.cleanup();
    }
  });

  test("Nichtmitglied sieht Termin und Aktion nicht, der Server antwortet not_found", async ({ page, request }) => {
    const team = insertTeam(uniqueName());
    const id = insertAppointment(team, `Te${uniqueName(6)} Fremd`, "5 days");
    queryRows("UPDATE appointment SET status = 'cancelled' WHERE id = :'id'", { id });
    try {
      await page.goto(`/termine/${id}`);
      await expect(page.getByRole("heading", { level: 1, name: "Termin nicht gefunden" })).toBeVisible();
      await expect(page.getByRole("button", { name: /Weitere Aktionen/ })).toHaveCount(0);
      const response = await request.post("/api/v1/operations/appointment.reinstate", { data: { id }, headers: { origin: new URL(baseURL).origin } });
      expect(response.status()).toBe(404);
      expect((await response.json()).code).toBe("not_found");
      expect(status(id)).toBe("cancelled");
    } finally {
      queryRows("DELETE FROM appointment WHERE id = :'id'", { id });
    }
  });
});
