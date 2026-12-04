import { expect, test } from "@playwright/test";
import { expectNoA11yViolations } from "./support/axe";

test.describe("Browsersprache en-GB", () => {
  test.use({ locale: "en-GB" });

  test("Startseite ist englisch", async ({ page }) => {
    await page.goto("/");
    await expect(page.getByRole("heading", { level: 1, name: "Chronos" })).toBeVisible();
    await expect(page.getByText("Plan appointments with your leadership team")).toBeVisible();
    await expect(page.locator("html")).toHaveAttribute("lang", "en");
    await expectNoA11yViolations(page);
  });

  test("Seite „nicht gefunden“ ist englisch", async ({ page }) => {
    await page.goto("/unbekannt");
    await expect(page.getByRole("heading", { level: 1, name: "Page not found" })).toBeVisible();
    await expect(page.getByRole("link", { name: "Back to the start page" })).toBeVisible();
    await expect(page.locator("html")).toHaveAttribute("lang", "en");
    await expectNoA11yViolations(page);
  });
});

test.describe("Browsersprache fr-FR (nicht vorhanden)", () => {
  test.use({ locale: "fr-FR" });

  test("fällt auf Deutsch zurück", async ({ page }) => {
    await page.goto("/unbekannt");
    await expect(page.getByRole("heading", { level: 1, name: "Seite nicht gefunden" })).toBeVisible();
    await expect(page.locator("html")).toHaveAttribute("lang", "de");
  });
});

test.describe("Browsersprache de-DE", () => {
  test.use({ locale: "de-DE" });

  test("Seite „nicht gefunden“ ist deutsch und barrierefrei", async ({ page }) => {
    await page.goto("/unbekannt");
    await expect(page.getByRole("heading", { level: 1, name: "Seite nicht gefunden" })).toBeVisible();
    await expect(page.locator("html")).toHaveAttribute("lang", "de");
    await expectNoA11yViolations(page);
  });
});
