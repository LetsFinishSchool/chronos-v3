import { expect, test } from "@playwright/test";
import { openPreview } from "./support";

const TITLE = "Termin absagen?";

test.describe("Dialog", () => {
  test("ist geschlossen nicht im Zugänglichkeitsbaum", async ({ page }) => {
    await openPreview(page);
    await expect(page.getByRole("dialog")).toHaveCount(0);
  });

  test("Öffnen setzt den Fokus in den Dialog; per Rolle und Namen auffindbar", async ({ page }) => {
    await openPreview(page);
    await page.getByRole("button", { name: "Dialog öffnen" }).click();

    const dialog = page.getByRole("dialog", { name: TITLE });
    await expect(dialog).toBeVisible();
    await expect(dialog.getByRole("heading", { level: 2, name: TITLE })).toBeVisible();
    await expect(dialog.getByRole("button", { name: "Schließen" })).toBeFocused();
    expect(await dialog.evaluate((el) => el.contains(document.activeElement))).toBe(true);
  });

  test("Hintergrund ist inert, Tab erreicht nie ein Element außerhalb des Dialogs", async ({ page }) => {
    await openPreview(page);
    await page.getByRole("button", { name: "Dialog öffnen" }).click();
    const dialog = page.getByRole("dialog", { name: TITLE });

    expect(await dialog.evaluate((el) => el.matches(":modal"))).toBe(true);
    for (let i = 0; i < 8; i++) {
      await page.keyboard.press("Tab");
      // Am Ende der Reihenfolge verlässt der Fokus die Seite (Browseroberfläche), dann ist body aktiv.
      expect(await dialog.evaluate((el) => el.contains(document.activeElement) || document.activeElement === document.body)).toBe(true);
    }

    await page.getByRole("button", { name: "Primär", exact: true }).click({ force: true });
    await expect(page.getByRole("status", { name: "Klicks" })).toHaveText("0");
  });

  test("Escape schließt, der Fokus liegt danach wieder auf dem Auslöser", async ({ page }) => {
    await openPreview(page);
    const trigger = page.getByRole("button", { name: "Dialog öffnen" });
    await trigger.click();
    await expect(page.getByRole("dialog", { name: TITLE })).toBeVisible();

    await page.keyboard.press("Escape");
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(trigger).toBeFocused();
  });

  test("Schließen-Button und Aktionen schließen und geben den Fokus zurück; das Wiederöffnen funktioniert", async ({ page }) => {
    await openPreview(page);
    const trigger = page.getByRole("button", { name: "Dialog öffnen" });

    for (const name of ["Schließen", "Abbrechen", "Absagen"]) {
      await trigger.click();
      const dialog = page.getByRole("dialog", { name: TITLE });
      await expect(dialog).toBeVisible();
      await dialog.getByRole("button", { name, exact: true }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);
      await expect(trigger).toBeFocused();
    }
    await expect(page.getByRole("status", { name: "Klicks" })).toHaveText("1");
  });

  test("Mobil volle Breite, ab Tablet höchstens size.text-max", async ({ page }) => {
    await openPreview(page);

    await page.setViewportSize({ width: 320, height: 800 });
    await page.getByRole("button", { name: "Dialog öffnen" }).click();
    const dialog = page.getByRole("dialog", { name: TITLE });
    expect((await dialog.boundingBox())!.width).toBe(320);
    await page.keyboard.press("Escape");

    await page.setViewportSize({ width: 1280, height: 800 });
    await page.getByRole("button", { name: "Dialog öffnen" }).click();
    const wide = (await dialog.boundingBox())!.width;
    expect(wide).toBeLessThanOrEqual(576);
    expect(wide).toBeGreaterThan(320);
  });

  test("Schließen-Button ist mindestens 24 × 24 px groß", async ({ page }) => {
    await openPreview(page);
    await page.getByRole("button", { name: "Dialog öffnen" }).click();
    const box = await page.getByRole("dialog", { name: TITLE }).getByRole("button", { name: "Schließen" }).boundingBox();
    expect(box!.width).toBeGreaterThanOrEqual(24);
    expect(box!.height).toBeGreaterThanOrEqual(24);
  });
});
