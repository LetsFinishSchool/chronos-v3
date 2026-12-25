import { expect, test } from "@playwright/test";
import { openPreview, SCHEMES, WIDTHS } from "./support";

const COUNTER = "Textbereich mit Zähler";
const BUBBLE = "Nachrichtenblase";

test.describe("Textbereich mit Zähler", () => {
  test("zeigt alle Zustände mit Zähler „n / max“", async ({ page }) => {
    await openPreview(page);
    await expect(page.getByRole("heading", { level: 2, name: COUNTER, exact: true })).toBeVisible();

    const counters: Record<string, string> = {
      "Nachricht": "0 / 20",
      "Nachricht mit Text": "38 / 2000",
      "Nachricht nahe am Limit": "1872 / 2000",
      "Nachricht über dem Limit": "2032 / 2000",
      "Nachricht mit Fehler": "0 / 2000",
      "Nachricht mit Hinweis": "0 / 2000",
      "Nachricht deaktiviert": "23 / 2000",
    };
    for (const [label, counter] of Object.entries(counters)) {
      const field = page.getByLabel(label, { exact: true });
      await expect(field).toHaveAccessibleDescription(new RegExp(`${counter.replace("/", "\\/")}$`));
    }
  });

  test("über dem Limit: Fehlerzustand mit Meldung, Zähler in der Warnfarbe unterscheidet sich vom Normalzustand", async ({ page }) => {
    await openPreview(page);
    const over = page.getByLabel("Nachricht über dem Limit", { exact: true });
    await expect(over).toHaveAttribute("aria-invalid", "true");
    await expect(over).toHaveAccessibleDescription("Höchstens 2.000 Zeichen erlaubt. 2032 / 2000");
    await expect(page.getByLabel("Nachricht mit Text", { exact: true })).not.toHaveAttribute("aria-invalid", /.*/);

    const color = (text: string) => page.getByText(text, { exact: true }).evaluate((el) => getComputedStyle(el).color);
    const colors = new Set([await color("38 / 2000"), await color("1872 / 2000"), await color("2032 / 2000"), await color("23 / 2000")]);
    expect(colors.size).toBe(4);
  });

  test("Tastatur: Tippen zählt, die Live-Region meldet nur beim Erreichen der Schwellen", async ({ page }) => {
    await openPreview(page);
    const field = page.getByLabel("Nachricht", { exact: true });
    const region = field.locator("xpath=ancestor::div[contains(@class,'field')][1]").locator("[aria-live=polite]");

    await field.focus();
    await page.keyboard.type("x".repeat(17));
    await expect(page.getByText("17 / 20", { exact: true })).toBeVisible();
    await expect(region).toHaveText("");

    await page.keyboard.type("x");
    await expect(region).toHaveText("Noch 2 Zeichen");
    await page.keyboard.type("x");
    await expect(page.getByText("19 / 20", { exact: true })).toBeVisible();
    await expect(region).toHaveText("Noch 2 Zeichen");

    await page.keyboard.type("xx");
    await expect(region).toHaveText("1 Zeichen zu viel");
    await expect(field).toHaveAttribute("aria-invalid", "true");
    await page.keyboard.type("x");
    await expect(page.getByText("22 / 20", { exact: true })).toBeVisible();
    await expect(region).toHaveText("1 Zeichen zu viel");

    await page.keyboard.press("Backspace");
    await page.keyboard.press("Backspace");
    await expect(field).not.toHaveAttribute("aria-invalid", /.*/);
    await expect(region).toHaveText("Noch 0 Zeichen");
    await page.keyboard.press("Backspace");
    await expect(page.getByText("19 / 20", { exact: true })).toBeVisible();
    await expect(region).toHaveText("Noch 0 Zeichen");
  });

  test("eingefügter Text wird nicht gekürzt", async ({ page }) => {
    await openPreview(page);
    const field = page.getByLabel("Nachricht", { exact: true });
    await field.fill("y".repeat(30));
    await expect(field).toHaveValue("y".repeat(30));
    await expect(page.getByText("30 / 20", { exact: true })).toBeVisible();
  });

  test("deaktiviert ist nicht fokussierbar", async ({ page }) => {
    await openPreview(page);
    const field = page.getByLabel("Nachricht deaktiviert", { exact: true });
    await expect(field).toBeDisabled();
  });
});

test.describe("Nachrichtenblase", () => {
  test("zeigt alle Arten: fremd, eigen, gemeldet, gelöscht und vier Systemnachrichten", async ({ page }) => {
    await openPreview(page);
    const section = page.getByRole("region", { name: BUBBLE });
    await expect(section.getByRole("listitem")).toHaveCount(9);

    await expect(section.getByText("Emma Brandt", { exact: true })).toBeVisible();
    await expect(section.getByText("Du", { exact: true })).toBeVisible();
    await expect(section.getByText("Unbekannt", { exact: true })).toBeVisible();
    await expect(section.getByText("Von dir gemeldet", { exact: true })).toBeVisible();
    await expect(section.getByText("Nachricht gelöscht", { exact: true })).toBeVisible();
    for (const text of ["Termin verschoben", "Ort geändert", "Termin entfällt", "Termin findet wieder statt"]) {
      await expect(section.getByText(text)).toBeVisible();
    }
    await expect(section.getByRole("button", { name: "Weitere Aktionen" })).toHaveCount(4);
  });

  test("gemeldet: der Hinweis ist die Beschreibung der Blase", async ({ page }) => {
    await openPreview(page);
    const bubble = page.getByText("Das ist doch Quatsch.", { exact: true }).locator("xpath=ancestor::div[@aria-describedby]");
    await expect(bubble).toHaveAccessibleDescription("Von dir gemeldet");
  });

  test("Tastatur: der Menü-Button ist erreichbar und löst mit Enter aus", async ({ page }) => {
    await openPreview(page);
    const button = page.getByRole("region", { name: BUBBLE }).getByRole("button", { name: "Weitere Aktionen" }).first();
    await button.focus();
    await expect(button).toBeFocused();
    await page.keyboard.press("Enter");
    await expect(page.getByRole("status", { name: "Klicks" })).toHaveText("1");
  });

  test("eigene Nachrichten stehen rechts, fremde links, der Menü-Button außen", async ({ page }) => {
    await page.setViewportSize({ width: 480, height: 900 });
    await openPreview(page);
    const section = page.getByRole("region", { name: BUBBLE });
    const box = async (text: string) => (await section.getByText(text, { exact: true }).locator("xpath=ancestor::div[contains(@class,'row')]").boundingBox())!;
    const bubbleOf = async (text: string) => (await section.getByText(text, { exact: true }).locator("xpath=ancestor::div[contains(@class,'bubble')]").boundingBox())!;
    const menuOf = async (text: string) => (await section.getByText(text, { exact: true }).locator("xpath=ancestor::div[contains(@class,'row')]").getByRole("button").boundingBox())!;

    const own = await bubbleOf("Getränke übernehme ich.");
    const other = await bubbleOf("Bin etwas später da.");
    const row = await box("Bin etwas später da.");
    expect(other.x).toBeCloseTo(row.x, 0);
    expect(own.x + own.width).toBeCloseTo(row.x + row.width, 0);
    expect((await menuOf("Getränke übernehme ich.")).x + (await menuOf("Getränke übernehme ich.")).width).toBeLessThanOrEqual(own.x);
    expect((await menuOf("Bin etwas später da.")).x).toBeGreaterThanOrEqual(other.x + other.width);
  });

  test("Zeilenumbrüche im Text bleiben erhalten", async ({ page }) => {
    await openPreview(page);
    const text = page.getByText("Ich bringe Kuchen mit.", { exact: false }).first();
    expect(await text.evaluate((el) => getComputedStyle(el.closest(".text") ?? el).whiteSpace)).toBe("pre-wrap");
  });
});

test.describe("Beide Komponenten: Maße", () => {
  for (const width of WIDTHS) {
    for (const scheme of SCHEMES) {
      test(`bei ${width} px, ${scheme}: nichts läuft über den Rand, Blasen bleiben unter der Textbreite`, async ({ page }) => {
        await page.setViewportSize({ width, height: 900 });
        await page.emulateMedia({ colorScheme: scheme });
        await openPreview(page);

        expect(await page.evaluate(() => document.documentElement.scrollWidth <= document.documentElement.clientWidth)).toBe(true);
        const maxWidth = await page.evaluate(() => parseFloat(getComputedStyle(document.documentElement).getPropertyValue("--size-text-max")));
        for (const el of await page.locator(".bubble").all()) {
          const box = (await el.boundingBox())!;
          expect(box.x).toBeGreaterThanOrEqual(0);
          expect(box.x + box.width).toBeLessThanOrEqual(width);
          expect(box.width).toBeLessThanOrEqual(maxWidth);
        }
        for (const textarea of await page.locator("textarea").all()) {
          const box = (await textarea.boundingBox())!;
          expect(box.x + box.width).toBeLessThanOrEqual(width);
        }
      });
    }
  }
});
