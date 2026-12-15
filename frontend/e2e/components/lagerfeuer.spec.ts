import { expect, test } from "@playwright/test";
import { openPreview } from "./support";

test.describe("Lagerfeuer: Form und Maße", () => {
  test("Button ist eine Pille mit Höhe size.control, Icon-Button rund mit 44 px", async ({ page }) => {
    await openPreview(page);
    const control = await page.evaluate(() => getComputedStyle(document.documentElement).getPropertyValue("--size-control").trim());
    const button = page.getByRole("button", { name: "Primär", exact: true });
    const style = await button.evaluate((el) => ({ radius: getComputedStyle(el).borderTopLeftRadius, height: el.getBoundingClientRect().height }));
    expect(style.height).toBe(parseFloat(control));
    expect(parseFloat(style.radius)).toBeGreaterThanOrEqual(style.height / 2);

    const close = page.getByRole("button", { name: "Schließen" }).first();
    const box = (await close.boundingBox())!;
    expect(box).toMatchObject({ width: 44, height: 44 });
    expect(parseFloat(await close.evaluate((el) => getComputedStyle(el).borderTopLeftRadius))).toBeGreaterThanOrEqual(22);
  });

  test.describe("Felder", () => {
    test("Höhe size.control, radius.lg, Fehlerrahmen in border.danger", async ({ page }) => {
    await openPreview(page);
    const field = page.getByLabel("Name", { exact: true });
    expect(await field.evaluate((el) => ({ h: el.getBoundingClientRect().height, r: getComputedStyle(el).borderTopLeftRadius }))).toEqual({
      h: 44,
      r: "12px",
    });
    const danger = await page.evaluate(() => {
      const probe = document.createElement("span");
      probe.style.color = "var(--border-danger)";
      document.body.append(probe);
      const color = getComputedStyle(probe).color;
      probe.remove();
      return color;
    });
    expect(await page.getByLabel("Name mit Fehler").evaluate((el) => getComputedStyle(el).borderTopColor)).toBe(danger);
    });
  });

  test("Alert, Karte und Liste haben die Radien aus dem Entwurf", async ({ page }) => {
    await openPreview(page);
    const radius = (locator: ReturnType<typeof page.locator>) => locator.first().evaluate((el) => getComputedStyle(el).borderTopLeftRadius);
    expect(await radius(page.getByRole("status").filter({ hasText: "Der Termin wurde verschoben." }))).toBe("12px");
    expect(await radius(page.getByRole("article"))).toBe("20px");
    expect(await radius(page.getByRole("list").first())).toBe("20px");
  });

  test("Skelett schimmert nur ohne reduzierte Bewegung", async ({ page }) => {
    await openPreview(page);
    const bar = page.getByRole("list").nth(2).locator(".bar");
    expect(await bar.evaluate((el) => getComputedStyle(el).animationName)).toMatch(/shimmer$/);
    await page.emulateMedia({ reducedMotion: "reduce" });
    expect(await bar.evaluate((el) => getComputedStyle(el).animationName)).toBe("none");
  });
});

test.describe("Lagerfeuer: Dialog", () => {
  test("unter 768 px Bottom Sheet mit Griff am unteren Rand", async ({ page }) => {
    await page.setViewportSize({ width: 320, height: 800 });
    await page.emulateMedia({ reducedMotion: "reduce" });
    await openPreview(page);
    await page.getByRole("button", { name: "Dialog öffnen" }).click();
    const dialog = page.getByRole("dialog");
    const box = (await dialog.boundingBox())!;
    expect(box.y + box.height).toBeCloseTo(800, 0);
    expect(box.width).toBe(320);
    expect(await dialog.locator(".handle").isVisible()).toBe(true);
    expect(await dialog.evaluate((el) => getComputedStyle(el, "::backdrop").backgroundColor)).not.toBe("rgba(0, 0, 0, 0)");
  });

  test("ab 768 px mittig mit radius.2xl und ohne Griff", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.emulateMedia({ reducedMotion: "reduce" });
    await openPreview(page);
    await page.getByRole("button", { name: "Dialog öffnen" }).click();
    const dialog = page.getByRole("dialog");
    const box = (await dialog.boundingBox())!;
    expect(box.x + box.width / 2).toBeCloseTo(640, 0);
    expect(box.y + box.height / 2).toBeCloseTo(400, 0);
    expect(await dialog.locator(".handle").isVisible()).toBe(false);
    expect(await dialog.evaluate((el) => getComputedStyle(el).borderTopLeftRadius)).toBe("28px");
  });
});
