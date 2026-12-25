import { expect, test } from "@playwright/test";
import { expectNoA11yViolations } from "../support/axe";
import { openPreview, SCHEMES, WIDTHS } from "./support";

test.describe("Vorschau: Barrierefreiheit", () => {
  for (const width of WIDTHS) {
    for (const scheme of SCHEMES) {
      test(`keine axe-Verstöße bei ${width} px, ${scheme}`, async ({ page }) => {
        await page.setViewportSize({ width, height: 900 });
        await page.emulateMedia({ colorScheme: scheme });
        await openPreview(page);
        await expectNoA11yViolations(page);
      });

      test(`keine axe-Verstöße mit geöffnetem Dialog bei ${width} px, ${scheme}`, async ({ page }) => {
        await page.setViewportSize({ width, height: 900 });
        await page.emulateMedia({ colorScheme: scheme });
        await openPreview(page);
        await page.getByRole("button", { name: "Dialog öffnen" }).click();
        await expect(page.getByRole("dialog", { name: "Termin absagen?" })).toBeVisible();
        await expectNoA11yViolations(page);
      });

      for (const [trigger, title] of [
        ["Gestapelte Aktionen öffnen", "Team löschen?"],
        ["Gestapelte Aktionen laden öffnen", "Team wird gelöscht"],
      ]) {
        test(`keine axe-Verstöße mit geöffnetem Dialog „${trigger}“ bei ${width} px, ${scheme}`, async ({ page }) => {
          await page.setViewportSize({ width, height: 900 });
          await page.emulateMedia({ colorScheme: scheme });
          await openPreview(page);
          await page.getByRole("button", { name: trigger, exact: true }).click();
          await expect(page.getByRole("dialog", { name: title })).toBeVisible();
          await expectNoA11yViolations(page);
        });
      }
    }
  }
});

test("jede Komponente hat in der Vorschau eine Überschrift", async ({ page }) => {
  await openPreview(page);
  for (const name of ["Button", "Badge", "Alert", "Karte", "Liste", "Eingabefelder", "Textbereich mit Zähler", "Nachrichtenblase", "Aktionsmenü", "Dialog"]) {
    await expect(page.getByRole("heading", { level: 2, name, exact: true })).toBeVisible();
  }
});

test("Tab erreicht jeden aktiven Button und jeden Schließen-Button, aber keinen deaktivierten oder ladenden", async ({ page }) => {
  await openPreview(page);

  const names: string[] = [];
  const tabStops = await page.locator("button:enabled:visible, input:enabled:visible, textarea:enabled:visible, select:enabled:visible").count();
  for (let i = 0; i < tabStops; i++) {
    await page.keyboard.press("Tab");
    names.push(
      await page.evaluate(() => {
        const el = document.activeElement;
        return el?.tagName === "BUTTON" ? (el.getAttribute("aria-label") ?? el.textContent?.trim() ?? "") : "";
      }),
    );
  }
  for (const label of ["Primär", "Sekundär", "Gefahr", "Abbrechen"]) expect(names).toContain(label);
  expect(names.filter((n) => n === "Schließen")).toHaveLength(4);
  expect(names.filter((n) => /deaktiviert|lädt/.test(n))).toEqual([]);
});

test("fokussierte Bedienelemente haben einen 2-px-Fokusrahmen in focus.ring", async ({ page }) => {
  await openPreview(page);
  const ring = await page.evaluate(() => getComputedStyle(document.documentElement).getPropertyValue("--focus-ring").trim());
  const probe = await page.evaluate((value) => {
    const el = document.createElement("span");
    el.style.color = value;
    document.body.append(el);
    const rgb = getComputedStyle(el).color;
    el.remove();
    return rgb;
  }, ring);

  for (const name of ["Primär", "Schließen"]) {
    await page.getByRole("button", { name, exact: true }).first().focus();
    await page.keyboard.press("Shift+Tab");
    await page.keyboard.press("Tab");
    const style = await page.evaluate(() => {
      const s = getComputedStyle(document.activeElement!);
      return { width: s.outlineWidth, style: s.outlineStyle, color: s.outlineColor };
    });
    expect(style).toEqual({ width: "2px", style: "solid", color: probe });
  }
});

test("deaktivierte und ladende Buttons lösen nicht aus, aktive schon", async ({ page }) => {
  await openPreview(page);
  const clicks = page.getByRole("status", { name: "Klicks" });
  await expect(clicks).toHaveText("0");

  for (const variant of ["Primär", "Sekundär", "Gefahr"]) {
    await expect(page.getByRole("button", { name: `${variant} deaktiviert` })).toBeDisabled();
    const loading = page.getByRole("button", { name: `${variant} lädt …` });
    await expect(loading).toBeDisabled();
    await expect(loading).toHaveAttribute("aria-busy", "true");
    await expect(loading).toContainText("lädt …");
    await page.getByRole("button", { name: `${variant} deaktiviert` }).click({ force: true });
    await loading.click({ force: true });
  }
  await expect(clicks).toHaveText("0");

  await page.getByRole("button", { name: "Primär", exact: true }).click();
  await page.getByRole("button", { name: "Abbrechen" }).press("Enter");
  await expect(clicks).toHaveText("2");
});

test("Buttons haben den Typ button, Schließen-Buttons den Namen aus dem Katalog", async ({ page }) => {
  await openPreview(page);
  for (const button of await page.getByRole("button").all()) {
    await expect(button).toHaveAttribute("type", "button");
  }
  await page.getByRole("button", { name: "Schließen" }).first().click();
  await expect(page.getByRole("status", { name: "Geschlossen" })).toHaveText("1");
});

test("Alerts: warning und danger haben die Rolle alert, info und success die Rolle status", async ({ page }) => {
  await openPreview(page);
  const alerts = [
    { text: "Es fehlen noch Rückmeldungen.", role: "alert" },
    { text: "Die Rückmeldung konnte nicht gespeichert werden.", role: "alert" },
    { text: "Der Termin wurde verschoben.", role: "status" },
    { text: "Die Rückmeldung ist gespeichert.", role: "status" },
  ] as const;
  for (const { text, role } of alerts) {
    await expect(page.getByRole(role).filter({ hasText: `${text} (mit Schließen)` })).toHaveCount(1);
    await expect(page.getByRole(role).filter({ hasText: `${text} (ohne Schließen)` })).toHaveCount(1);
  }
  await expect(page.getByRole("alert")).toHaveCount(4);
});

test("Liste: leer zeigt den Leertext, laden den Statustext mit aria-busy", async ({ page }) => {
  await openPreview(page);
  const lists = page.getByRole("region", { name: "Liste" }).getByRole("list");
  await expect(lists).toHaveCount(3);

  await expect(lists.nth(0).getByRole("listitem")).toHaveCount(3);
  await expect(lists.nth(1)).toContainText("Keine Einträge.");
  await expect(lists.nth(1)).not.toHaveAttribute("aria-busy", "true");
  await expect(lists.nth(2)).toHaveAttribute("aria-busy", "true");
  await expect(lists.nth(2).getByRole("status")).toHaveText("Lädt …");
});

test("Karte: Überschrift der gewählten Ebene, Aktion nur wo übergeben", async ({ page }) => {
  await openPreview(page);
  await expect(page.getByRole("article")).toHaveCount(2);
  await expect(page.getByRole("heading", { level: 3, name: "Probe am Samstag", exact: true })).toBeVisible();
  await expect(page.getByRole("article").nth(0).getByRole("button")).toHaveCount(0);
  await expect(page.getByRole("article").nth(1).getByRole("button", { name: "Abbrechen" })).toBeVisible();
});

test("Bedienelemente sind mindestens 24 × 24 px groß", async ({ page }) => {
  await openPreview(page);
  for (const button of await page.getByRole("button").all()) {
    const box = await button.boundingBox();
    expect(box!.width).toBeGreaterThanOrEqual(24);
    expect(box!.height).toBeGreaterThanOrEqual(24);
  }
});

test("Alert-Symbole und Schließen-Kreuz sind SVG, verborgen für Screenreader, 24 px; Schließen-Button ist 44 px", async ({ page }) => {
  await openPreview(page);
  const alerts = page.getByRole("alert").or(page.getByRole("status")).filter({ hasText: "(mit Schließen)" });
  await expect(alerts).toHaveCount(4);
  for (const alert of await alerts.all()) {
    const icons = alert.locator("svg");
    await expect(icons).toHaveCount(2);
    for (const icon of await icons.all()) {
      await expect(icon).toHaveAttribute("aria-hidden", "true");
      expect(await icon.boundingBox()).toMatchObject({ width: 24, height: 24 });
    }
    expect(await alert.getByRole("button", { name: "Schließen" }).boundingBox()).toMatchObject({ width: 44, height: 44 });
  }
});
