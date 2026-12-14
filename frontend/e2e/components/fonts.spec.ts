import { expect, test } from "@playwright/test";
import { openPreview } from "./support";

test("Vorschau: Überschriften in Nunito, Fließtext in Inter", async ({ page }) => {
  await openPreview(page);
  await page.evaluate(() => document.fonts.ready);
  await expect(page.getByRole("heading", { level: 1 })).toHaveCSS("font-family", /^Nunito,/);
  await expect(page.getByRole("heading", { level: 2 }).first()).toHaveCSS("font-family", /^Nunito,/);
  await expect(page.locator("body")).toHaveCSS("font-family", /^Inter,/);

  await page.getByRole("button", { name: "Dialog öffnen" }).click();
  await expect(page.getByRole("dialog").getByRole("heading", { level: 2 })).toHaveCSS("font-family", /^Nunito,/);
});
