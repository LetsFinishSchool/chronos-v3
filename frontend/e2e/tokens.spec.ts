import { expect, test } from "@playwright/test";
import tokens from "../../designs/tokens/tokens.json";
import { resolveRgb, type TokenTree } from "../app/src/lib/tokens/resolve";
import { expectNoA11yViolations } from "./support/axe";

for (const mode of ["light", "dark"] as const) {
  test(`Startseite im Modus ${mode}: Hintergrund aus bg.page, keine Verstöße`, async ({ page }) => {
    await page.emulateMedia({ colorScheme: mode });
    await page.goto("/");
    await expect(page.getByRole("heading", { level: 1 })).toBeVisible();

    const [r, g, b] = resolveRgb(tokens as unknown as TokenTree, `semantic.${mode}.bg.page`);
    await expect(page.locator("body")).toHaveCSS("background-color", `rgb(${r}, ${g}, ${b})`);
    await expectNoA11yViolations(page);
  });

  test(`Seite „nicht gefunden“ im Modus ${mode}: keine Verstöße`, async ({ page }) => {
    await page.emulateMedia({ colorScheme: mode });
    await page.goto("/unbekannt");
    await expect(page.getByRole("heading", { level: 1, name: "Seite nicht gefunden" })).toBeVisible();
    await expectNoA11yViolations(page);
  });
}
