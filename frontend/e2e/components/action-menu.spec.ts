import { expect, test } from "@playwright/test";
import { expectNoA11yViolations } from "../support/axe";
import { openPreview, SCHEMES, WIDTHS } from "./support";

const TRIGGER = "Aktionen";
const DISABLED_TRIGGER = "Aktionen mit gesperrtem Eintrag";

test.describe("Aktionsmenü", () => {
  test("geschlossen: Button mit Beschriftung, aria-haspopup und aria-expanded=false, kein Menü im Baum", async ({ page }) => {
    await openPreview(page);
    const trigger = page.getByRole("button", { name: TRIGGER, exact: true });
    await expect(trigger).toHaveAttribute("aria-haspopup", "menu");
    await expect(trigger).toHaveAttribute("aria-expanded", "false");
    await expect(page.getByRole("menu")).toHaveCount(0);
  });

  test("Klick öffnet das Menü, der Fokus liegt auf dem ersten Eintrag", async ({ page }) => {
    await openPreview(page);
    const trigger = page.getByRole("button", { name: TRIGGER, exact: true });
    await trigger.click();
    const menu = page.getByRole("menu", { name: TRIGGER });
    await expect(menu).toBeVisible();
    await expect(trigger).toHaveAttribute("aria-expanded", "true");
    await expect(menu.getByRole("menuitem")).toHaveText([/Bearbeiten/, /Melden/, /Löschen/]);
    await expect(menu.getByRole("menuitem", { name: "Bearbeiten" })).toBeFocused();
  });

  test("Pfeiltasten wandern im Kreis, Home und Ende springen", async ({ page }) => {
    await openPreview(page);
    await page.getByRole("button", { name: TRIGGER, exact: true }).click();
    const menu = page.getByRole("menu");
    await page.keyboard.press("ArrowDown");
    await expect(menu.getByRole("menuitem", { name: "Melden" })).toBeFocused();
    await page.keyboard.press("End");
    await expect(menu.getByRole("menuitem", { name: "Löschen" })).toBeFocused();
    await page.keyboard.press("ArrowDown");
    await expect(menu.getByRole("menuitem", { name: "Bearbeiten" })).toBeFocused();
    await page.keyboard.press("ArrowUp");
    await expect(menu.getByRole("menuitem", { name: "Löschen" })).toBeFocused();
    await page.keyboard.press("Home");
    await expect(menu.getByRole("menuitem", { name: "Bearbeiten" })).toBeFocused();
  });

  test("Pfeil nach unten am geschlossenen Button öffnet das Menü", async ({ page }) => {
    await openPreview(page);
    await page.getByRole("button", { name: TRIGGER, exact: true }).focus();
    await page.keyboard.press("ArrowDown");
    await expect(page.getByRole("menuitem", { name: "Bearbeiten" })).toBeFocused();
  });

  test("Escape schließt und gibt den Fokus an den Button zurück", async ({ page }) => {
    await openPreview(page);
    const trigger = page.getByRole("button", { name: TRIGGER, exact: true });
    await trigger.click();
    await page.keyboard.press("Escape");
    await expect(page.getByRole("menu")).toHaveCount(0);
    await expect(trigger).toBeFocused();
    await expect(trigger).toHaveAttribute("aria-expanded", "false");
  });

  test("Auswahl per Enter löst den Eintrag aus, schließt und gibt den Fokus zurück", async ({ page }) => {
    await openPreview(page);
    const trigger = page.getByRole("button", { name: TRIGGER, exact: true });
    await trigger.click();
    await page.keyboard.press("ArrowDown");
    await page.keyboard.press("Enter");
    await expect(page.getByRole("menu")).toHaveCount(0);
    await expect(trigger).toBeFocused();
    await expect(page.getByRole("status", { name: "Klicks" })).toHaveText("1");
  });

  test("Auswahl per Klick (Maus oder Touch) löst den Eintrag aus", async ({ page }) => {
    await openPreview(page);
    await page.getByRole("button", { name: TRIGGER, exact: true }).click();
    await page.getByRole("menuitem", { name: "Löschen" }).click();
    await expect(page.getByRole("menu")).toHaveCount(0);
    await expect(page.getByRole("status", { name: "Klicks" })).toHaveText("1");
  });

  test("Klick daneben schließt ohne Auswahl; erneuter Klick auf den Button schließt ebenfalls", async ({ page }) => {
    await openPreview(page);
    const trigger = page.getByRole("button", { name: TRIGGER, exact: true });
    await trigger.click();
    await page.getByRole("heading", { level: 1 }).click();
    await expect(page.getByRole("menu")).toHaveCount(0);

    await trigger.click();
    await expect(page.getByRole("menu")).toBeVisible();
    await trigger.click();
    await expect(page.getByRole("menu")).toHaveCount(0);
    await expect(page.getByRole("status", { name: "Klicks" })).toHaveText("0");
  });

  test("Tab schließt das Menü", async ({ page }) => {
    await openPreview(page);
    await page.getByRole("button", { name: TRIGGER, exact: true }).click();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("menu")).toHaveCount(0);
  });

  test("deaktivierter Eintrag ist erreichbar, aber ohne Wirkung", async ({ page }) => {
    await openPreview(page);
    await page.getByRole("button", { name: DISABLED_TRIGGER, exact: true }).click();
    const item = page.getByRole("menuitem", { name: /Gemeldet/ });
    await expect(item).toHaveAttribute("aria-disabled", "true");
    await page.keyboard.press("ArrowDown");
    await expect(item).toBeFocused();
    await page.keyboard.press("Enter");
    await expect(page.getByRole("menu")).toBeVisible();
    await expect(page.getByRole("status", { name: "Klicks" })).toHaveText("0");
  });

  test("zerstörerischer Eintrag nutzt text.danger", async ({ page }) => {
    await openPreview(page);
    await page.getByRole("button", { name: TRIGGER, exact: true }).click();
    const colors = await page.evaluate(() => {
      const probe = document.createElement("span");
      document.body.append(probe);
      probe.style.color = "var(--text-danger)";
      const danger = getComputedStyle(probe).color;
      probe.remove();
      const item = [...document.querySelectorAll("[role=menuitem]")].find((el) => el.textContent?.includes("Löschen"))!;
      return { danger, item: getComputedStyle(item).color };
    });
    expect(colors.item).toBe(colors.danger);
  });

  for (const width of WIDTHS) {
    test(`${width} px: das Menü liegt vollständig im Fenster, auch am rechten Rand`, async ({ page }) => {
      await page.setViewportSize({ width, height: 800 });
      await page.emulateMedia({ reducedMotion: "reduce" });
      await openPreview(page);
      for (const name of [TRIGGER, "Aktionen am rechten Rand"]) {
        await page.getByRole("button", { name, exact: true }).click();
        const box = (await page.getByRole("menu").boundingBox())!;
        expect(box.x).toBeGreaterThanOrEqual(0);
        expect(box.x + box.width).toBeLessThanOrEqual(width);
        expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
        await page.keyboard.press("Escape");
      }
    });
  }

  test("Einträge sind mindestens 44 px hoch", async ({ page }) => {
    await openPreview(page);
    await page.getByRole("button", { name: TRIGGER, exact: true }).click();
    for (const item of await page.getByRole("menuitem").all()) {
      expect((await item.boundingBox())!.height).toBeGreaterThanOrEqual(44);
    }
  });

  test("ein Container mit overflow: hidden schneidet das Menü nicht ab", async ({ page }) => {
    await openPreview(page);
    await page.evaluate(() => {
      const row = document.querySelector("#h-menu")!.parentElement!.querySelector(".row")!;
      (row as HTMLElement).style.cssText += "overflow:hidden;height:48px;";
    });
    await page.getByRole("button", { name: TRIGGER, exact: true }).click();
    const menu = page.getByRole("menu");
    const box = (await menu.boundingBox())!;
    const rowBox = (await page.locator("#h-menu ~ .row").first().boundingBox())!;
    expect(box.y + box.height).toBeGreaterThan(rowBox.y + rowBox.height);
    const hit = await page.evaluate(([x, y]) => document.elementFromPoint(x, y)?.closest("[role=menu]") !== null, [box.x + 10, box.y + box.height - 10]);
    expect(hit).toBe(true);
  });

  for (const width of WIDTHS) {
    for (const scheme of SCHEMES) {
      for (const trigger of [TRIGGER, DISABLED_TRIGGER]) {
        test(`axe: „${trigger}“ geöffnet bei ${width} px, ${scheme}`, async ({ page }) => {
          await page.setViewportSize({ width, height: 900 });
          await page.emulateMedia({ colorScheme: scheme, reducedMotion: "reduce" });
          await openPreview(page);
          await page.getByRole("button", { name: trigger, exact: true }).click();
          await expect(page.getByRole("menu")).toBeVisible();
          await expectNoA11yViolations(page);
        });
      }
    }
  }
});

test.describe("Aktionsmenü per Touch", () => {
  test.use({ hasTouch: true, viewport: { width: 320, height: 800 } });

  test("Tippen öffnet, wählt aus und schließt; Tippen daneben schließt ohne Auswahl", async ({ page }) => {
    await openPreview(page);
    const trigger = page.getByRole("button", { name: TRIGGER, exact: true });

    await trigger.tap();
    await expect(page.getByRole("menu")).toBeVisible();
    await page.getByRole("heading", { level: 1 }).tap();
    await expect(page.getByRole("menu")).toHaveCount(0);
    await expect(page.getByRole("status", { name: "Klicks" })).toHaveText("0");

    await trigger.tap();
    await page.getByRole("menuitem", { name: "Melden" }).tap();
    await expect(page.getByRole("menu")).toHaveCount(0);
    await expect(page.getByRole("status", { name: "Klicks" })).toHaveText("1");
  });
});

