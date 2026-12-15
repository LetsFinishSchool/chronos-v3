import { expect, test, type Page } from "@playwright/test";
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

test.describe("Dialog mit gestapelten Aktionen", () => {
  const TITLE = "Team löschen?";
  const BUSY_TITLE = "Team wird gelöscht";
  const PRIMARY = "Team und 3 Unter-Teams endgültig löschen";

  async function open(page: Page, trigger: string, width: number, title = TITLE) {
    await page.setViewportSize({ width, height: 800 });
    // Die Einblendanimation verschiebt den Dialog, solange sie läuft; Maße lassen sich nur ohne sie messen.
    await page.emulateMedia({ reducedMotion: "reduce" });
    await openPreview(page);
    await page.getByRole("button", { name: trigger, exact: true }).click();
    const dialog = page.getByRole("dialog", { name: title });
    await expect(dialog).toBeVisible();
    return dialog;
  }

  async function focusOrder(page: Page, steps: number) {
    const names: string[] = [];
    for (let i = 0; i < steps; i++) {
      names.push(await page.evaluate(() => document.activeElement?.getAttribute("aria-label") ?? document.activeElement?.textContent?.trim() ?? ""));
      await page.keyboard.press("Tab");
    }
    return names;
  }

  test("320 px: untereinander in voller Breite, Haupt-Aktion oben, langer Text bricht um und läuft nicht über", async ({ page }) => {
    const dialog = await open(page, "Gestapelte Aktionen öffnen", 320);
    const primary = dialog.getByRole("button", { name: PRIMARY, exact: true });
    const cancel = dialog.getByRole("button", { name: "Abbrechen", exact: true });
    const [box, p, c] = [await dialog.boundingBox(), await primary.boundingBox(), await cancel.boundingBox()];

    expect(p!.x).toBeCloseTo(c!.x, 0);
    expect(p!.width).toBeCloseTo(c!.width, 0);
    expect(p!.width).toBeCloseTo(box!.width - 2 * 20, 0);
    expect(p!.y + p!.height).toBeLessThanOrEqual(c!.y);
    expect(c!.y - (p!.y + p!.height)).toBeCloseTo(8, 0);
    expect(c!.height).toBeGreaterThanOrEqual(44);
    expect(p!.height).toBeGreaterThan(c!.height * 1.4);
    expect(await primary.evaluate((el) => el.scrollWidth <= el.clientWidth)).toBe(true);
    expect(await dialog.evaluate((el) => el.scrollWidth <= el.clientWidth)).toBe(true);
    expect(p!.x + p!.width).toBeLessThanOrEqual(box!.x + box!.width);
  });

  for (const width of [768, 1280]) {
    test(`${width} px: nebeneinander, rechtsbündig, Abbrechen links`, async ({ page }) => {
      const dialog = await open(page, "Gestapelte Aktionen öffnen", width);
      const p = (await dialog.getByRole("button", { name: PRIMARY, exact: true }).boundingBox())!;
      const c = (await dialog.getByRole("button", { name: "Abbrechen", exact: true }).boundingBox())!;
      const box = (await dialog.boundingBox())!;

      expect(p.y).toBe(c.y);
      expect(c.x + c.width).toBeLessThan(p.x);
      expect(p.x + p.width).toBeCloseTo(box.x + box.width - 24, 0);
    });
  }

  test("Fokusreihenfolge folgt der Anordnung: mobil Schließen, Haupt-Aktion, Abbrechen", async ({ page }) => {
    await open(page, "Gestapelte Aktionen öffnen", 320);
    expect(await focusOrder(page, 3)).toEqual(["Schließen", PRIMARY, "Abbrechen"]);
  });

  test("Fokusreihenfolge folgt der Anordnung: ab Tablet Schließen, Abbrechen, Haupt-Aktion", async ({ page }) => {
    await open(page, "Gestapelte Aktionen öffnen", 1280);
    expect(await focusOrder(page, 3)).toEqual(["Schließen", "Abbrechen", PRIMARY]);
  });

  test("Wechsel der Breite bei offenem Dialog stellt die Reihenfolge um", async ({ page }) => {
    const dialog = await open(page, "Gestapelte Aktionen öffnen", 1280);
    await page.setViewportSize({ width: 320, height: 800 });
    // Die Media-Query-Änderung baut die Aktionen asynchron um; erst danach ist die Reihenfolge stabil.
    await expect(dialog.getByRole("button").nth(1)).toHaveAccessibleName(PRIMARY);
    await dialog.getByRole("button", { name: "Schließen" }).focus();
    expect(await focusOrder(page, 3)).toEqual(["Schließen", PRIMARY, "Abbrechen"]);
  });

  test("Haupt-Aktion und Abbrechen lösen aus und schließen", async ({ page }) => {
    const dialog = await open(page, "Gestapelte Aktionen öffnen", 320);
    await dialog.getByRole("button", { name: "Abbrechen", exact: true }).click();
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("status", { name: "Klicks" })).toHaveText("0");

    await page.getByRole("button", { name: "Gestapelte Aktionen öffnen", exact: true }).click();
    await page.getByRole("button", { name: PRIMARY, exact: true }).click();
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("status", { name: "Klicks" })).toHaveText("1");
  });

  for (const width of [320, 1280]) {
    test(`laden (${width} px): Abbrechen und Schließen gesperrt, Haupt-Aktion mit Ladezustand, Escape schließt nicht`, async ({ page }) => {
      const dialog = await open(page, "Gestapelte Aktionen laden öffnen", width, BUSY_TITLE);
      const close = dialog.getByRole("button", { name: "Schließen" });
      const cancel = dialog.getByRole("button", { name: "Abbrechen", exact: true });
      const primary = dialog.getByRole("button", { name: "Lädt …", exact: true });

      await expect(close).toBeDisabled();
      await expect(cancel).toBeDisabled();
      await expect(primary).toBeDisabled();
      await expect(primary).toHaveAttribute("aria-busy", "true");
      for (const el of [close, cancel]) {
        expect(await el.evaluate((node) => ({ bg: getComputedStyle(node).backgroundColor, text: getComputedStyle(node).color }))).toEqual(
          await page.evaluate(() => {
            // Ein eigenes Element je Wert: Bei reduzierter Bewegung läuft die Farbe sonst 1 ms lang über.
            const read = (token: string) => {
              const probe = document.createElement("span");
              document.body.append(probe);
              probe.style.color = `var(${token})`;
              const value = getComputedStyle(probe).color;
              probe.remove();
              return value;
            };
            return { bg: read("--bg-muted"), text: read("--text-muted") };
          }),
        );
      }

      // Chromium lässt das zweite Escape ohne Zwischenaktion am abgebrochenen `cancel` vorbei.
      for (let i = 0; i < 3; i++) await page.keyboard.press("Escape");
      await expect(dialog).toBeVisible();
      await expect(dialog).toHaveJSProperty("open", true);
      await close.click({ force: true });
      await expect(dialog).toBeVisible();
    });
  }

  test("ohne busy schließt Escape den gestapelten Dialog", async ({ page }) => {
    await open(page, "Gestapelte Aktionen öffnen", 320);
    await page.keyboard.press("Escape");
    await expect(page.getByRole("dialog")).toHaveCount(0);
  });
});
