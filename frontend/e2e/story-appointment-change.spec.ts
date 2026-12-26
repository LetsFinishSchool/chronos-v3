import { expect, test } from "@playwright/test";
import { personOf } from "./support/appointments";
import { createFixture, editButton, moreButton, openCancel, openDetail, openEdit } from "./support/appointment-detail";
import { expectNoA11yViolations } from "./support/axe";
import { fillWhen } from "./support/appointment-form";
import { queryRows } from "./support/db";

// Story #15 „Termin ändern, verschieben und entfallen lassen“: Verlauf und Ereignisse je Aktion prüft der erste Test per psql (wie in #98),
// Bedienbarkeit auf 320 px, Tastatur und Barrierefreiheit die weiteren.

test.describe("Story #15: Termin ändern, verschieben und entfallen lassen", () => {
  test("Verlaufseinträge und Ereignisse je Aktion: Ändern, Verschieben, Entfallenlassen", async ({ page, request }) => {
    const fixture = await createFixture(request);
    const person = personOf(fixture.team.id);
    const moved = new Date(Date.now() + 14 * 86_400_000).toISOString().slice(0, 10);
    try {
      await openDetail(page, fixture);

      let dialog = await openEdit(page, fixture.title);
      await dialog.getByRole("textbox", { name: "Ort (optional)" }).fill("Pfarrsaal");
      await dialog.getByRole("button", { name: "Speichern" }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);

      dialog = await openEdit(page, fixture.title);
      await fillWhen(dialog, "Beginn", moved, "17:00");
      await fillWhen(dialog, "Ende", moved, "18:00");
      await dialog.getByRole("button", { name: "Speichern" }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);

      dialog = await openCancel(page, fixture.title);
      await dialog.getByRole("button", { name: "Termin entfallen lassen" }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);

      const history = queryRows(
        "SELECT action, object_kind, actor FROM history WHERE object_id = :'id' ORDER BY occurred_at, id",
        { id: fixture.id },
      );
      expect(history).toEqual([
        ["appointment.create", "appointment", person],
        ["appointment.update", "appointment", person],
        ["appointment.update", "appointment", person],
        ["appointment.cancel", "appointment", person],
      ]);

      const events = queryRows("SELECT event, actor, payload->>'team_id' FROM outbox WHERE payload->>'id' = :'id' ORDER BY id", { id: fixture.id });
      const changed = queryRows("SELECT payload->>'changed' FROM outbox WHERE payload->>'id' = :'id' AND event = 'appointment.updated' ORDER BY id", { id: fixture.id });
      expect(changed).toEqual([['["location"]'], ['["starts_at", "ends_at"]']]);
      expect(events).toEqual([
        ["appointment.created", person, fixture.team.id],
        ["appointment.updated", person, fixture.team.id],
        ["appointment.updated", person, fixture.team.id],
        ["appointment.cancelled", person, fixture.team.id],
      ]);
    } finally {
      fixture.cleanup();
    }
  });

  test("entfällt: keine Bearbeiten-Aktion, Menü und Seite bleiben bedienbar", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      await openDetail(page, fixture);
      const dialog = await openCancel(page, fixture.title);
      await dialog.getByRole("button", { name: "Termin entfallen lassen" }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);
      await expect(editButton(page, fixture.title)).toHaveCount(0);
      await expect(page.getByRole("heading", { level: 1, name: fixture.title })).toBeVisible();
    } finally {
      fixture.cleanup();
    }
  });

  test("auf 320 px bedienbar: nichts läuft über, Aktionen stehen im Blick, Speichern und Entfallenlassen gelingen", async ({ page, request }) => {
    await page.setViewportSize({ width: 320, height: 568 });
    await page.emulateMedia({ reducedMotion: "reduce" });
    const fixture = await createFixture(request);
    try {
      await openDetail(page, fixture);
      expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(320);
      // Mobil nur Symbole, der Name steht im aria-label
      const edit = editButton(page, fixture.title);
      const box = (await edit.boundingBox())!;
      expect(box.x + box.width).toBeLessThanOrEqual(320);
      expect(box.width).toBeLessThanOrEqual(60);

      const dialog = await openEdit(page, fixture.title);
      const sheet = (await dialog.boundingBox())!;
      expect(sheet.width).toBe(320);
      expect(sheet.y + sheet.height).toBeCloseTo(568, 0);
      const save = (await dialog.getByRole("button", { name: "Speichern" }).boundingBox())!;
      expect(save.y + save.height).toBeLessThanOrEqual(568);
      await dialog.getByRole("textbox", { name: "Ort (optional)" }).fill("Pfarrsaal");
      await dialog.getByRole("button", { name: "Speichern" }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);

      await moreButton(page, fixture.title).click();
      const menu = (await page.getByRole("menu").boundingBox())!;
      expect(menu.x).toBeGreaterThanOrEqual(0);
      expect(menu.x + menu.width).toBeLessThanOrEqual(320);
      await page.getByRole("menuitem", { name: /^Entfallen lassen/ }).click();
      const cancel = page.getByRole("dialog");
      const buttons = await cancel.getByRole("button").all();
      for (const button of buttons) {
        const b = (await button.boundingBox())!;
        expect(b.x + b.width).toBeLessThanOrEqual(320);
        expect(b.y + b.height).toBeLessThanOrEqual(568);
      }
      await cancel.getByRole("button", { name: "Termin entfallen lassen" }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);
    } finally {
      fixture.cleanup();
    }
  });

  test("Tastatur: Bearbeiten und Entfallenlassen ohne Maus, Escape gibt den Fokus zurück", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      await openDetail(page, fixture);
      await editButton(page, fixture.title).focus();
      await page.keyboard.press("Enter");
      const dialog = page.getByRole("dialog", { name: "Termin bearbeiten" });
      await expect(dialog.getByRole("textbox", { name: "Titel" })).toBeFocused();
      await page.keyboard.press("Escape");
      await expect(page.getByRole("dialog")).toHaveCount(0);
      await expect(editButton(page, fixture.title)).toBeFocused();

      await moreButton(page, fixture.title).focus();
      await page.keyboard.press("Enter");
      await expect(page.getByRole("menuitem", { name: /^Entfallen lassen/ })).toBeFocused();
      await page.keyboard.press("Enter");
      const cancel = page.getByRole("dialog", { name: `Termin „${fixture.title}“ entfallen lassen?` });
      await expect(cancel.getByRole("button", { name: "Termin behalten" })).toBeFocused();
      await page.keyboard.press("Escape");
      await expect(page.getByRole("dialog")).toHaveCount(0);
      await expect(moreButton(page, fixture.title)).toBeFocused();
    } finally {
      fixture.cleanup();
    }
  });
});

const LANGUAGES = [
  { locale: "de-DE", edit: /bearbeiten$/, more: /^Weitere Aktionen/, cancelItem: /^Entfallen lassen/, cancelButton: "Termin entfallen lassen", save: "Speichern", editTitle: "Termin bearbeiten", wrong: "Titel" },
  { locale: "en-GB", edit: /^Edit appointment/, more: /^More actions/, cancelItem: /^Cancel/, cancelButton: "Cancel appointment", save: "Save", editTitle: "Edit appointment", wrong: "Title" },
] as const;

for (const language of LANGUAGES) {
  test.describe(`Barrierefreiheit von Bearbeiten und Entfallenlassen, ${language.locale}`, () => {
    test.use({ locale: language.locale });

    test("Detail, Menü, Dialoge, Feldfehler und entfallender Termin: axe ohne Verstöße", async ({ page, request }) => {
      const fixture = await createFixture(request);
      try {
        await page.goto(`/termine/${fixture.id}`);
        await page.getByRole("button", { name: language.edit }).waitFor();
        await expectNoA11yViolations(page);

        await page.getByRole("button", { name: language.more }).click();
        await expectNoA11yViolations(page);
        await page.keyboard.press("Escape");

        await page.getByRole("button", { name: language.edit }).click();
        const dialog = page.getByRole("dialog", { name: language.editTitle });
        await dialog.getByRole("textbox", { name: language.wrong, exact: true }).fill("");
        await expectNoA11yViolations(page);
        await dialog.getByRole("button", { name: language.save }).click();
        await expect(dialog.locator("[aria-invalid=true]").first()).toBeVisible();
        await expectNoA11yViolations(page);
        await page.setViewportSize({ width: 320, height: 568 });
        await expectNoA11yViolations(page);
        await page.keyboard.press("Escape");

        await page.getByRole("button", { name: language.more }).click();
        await page.getByRole("menuitem", { name: language.cancelItem }).click();
        await expectNoA11yViolations(page);
        await page.getByRole("dialog").getByRole("button", { name: language.cancelButton }).click();
        await expect(page.getByRole("dialog")).toHaveCount(0);
        await expectNoA11yViolations(page);

        await page.getByRole("button", { name: language.more }).click();
        await expectNoA11yViolations(page);
      } finally {
        fixture.cleanup();
      }
    });
  });
}
