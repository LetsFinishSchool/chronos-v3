import { expect, test, type Page } from "@playwright/test";
import { mockSession } from "./support/auth";
import { expectNoA11yViolations } from "./support/axe";
import { mockPush } from "./support/notifications";
import { failWith, FakeProfile } from "./support/profile";

const WIDTHS = [320, 768, 1280] as const;

const DE = {
  title: "Profil",
  name: "Anzeigename",
  language: "Sprache",
  save: "Speichern",
  saved: "Profil gespeichert",
  account: "Konto",
  logout: "Abmelden",
  required: "Gib einen Anzeigenamen ein.",
  tooLong: "Der Name darf höchstens 64 Zeichen lang sein.",
  saveError: "Das Profil konnte nicht gespeichert werden. Bitte versuche es erneut.",
  loadError: "Das Profil konnte nicht geladen werden.",
  retry: "Erneut versuchen",
};

const EN = {
  title: "Profile",
  name: "Display name",
  language: "Language",
  save: "Save",
  saved: "Profile saved",
  account: "Account",
  logout: "Sign out",
};

async function open(page: Page, fake = new FakeProfile(), path = "/profil") {
  await mockSession(page, { authenticated: true });
  // Chromium im Test meldet Benachrichtigungen als blockiert; die Push-Karte würde sonst eine zweite Warnung neben den Profilmeldungen zeigen.
  await mockPush(page);
  await fake.install(page);
  await page.goto(path);
  return fake;
}

async function ready(page: Page, text: { title: string; name: string } = DE) {
  await expect(page.getByRole("heading", { level: 1, name: text.title })).toBeVisible();
  await expect(page.getByLabel(text.name)).toBeVisible();
}

test.describe("Profilseite", () => {
  test("zeigt Name und Sprache, speichert beide und meldet „Gespeichert“", async ({ page }) => {
    const fake = await open(page);
    await ready(page);
    await expect(page.getByLabel(DE.name)).toHaveValue("Maria Becker");
    await expect(page.getByLabel(DE.language)).toHaveValue("");
    await expect(page.getByLabel(DE.language).locator("option")).toHaveText(["Browsersprache", "Deutsch", "English"]);

    await page.getByLabel(DE.name).fill("  Maria B.  ");
    await page.getByRole("button", { name: DE.save, exact: true }).click();
    await expect(page.getByRole("status").filter({ hasText: DE.saved })).toBeVisible();
    expect(fake.updates).toEqual([{ display_name: "Maria B.", language: null }]);
    await expect(page.getByLabel(DE.name)).toHaveValue("Maria B.");
    await expect(page.getByRole("button", { name: DE.save, exact: true })).toBeFocused();
  });

  test("das Konto-Menü zeigt den neuen Namen ohne Neuladen", async ({ page }) => {
    await open(page, new FakeProfile({ display_name: "Maria Becker", language: null }));
    await ready(page);
    await page.getByRole("button", { name: DE.account }).click();
    await expect(page.getByText("Maria Becker", { exact: true }).last()).toBeVisible();
    await page.keyboard.press("Escape");

    await page.getByLabel(DE.name).fill("Maria B.");
    await page.getByRole("button", { name: DE.save, exact: true }).click();
    await expect(page.getByText(DE.saved)).toBeVisible();
    await page.getByRole("button", { name: DE.account }).click();
    await expect(page.locator("[data-account-menu] .menu-name")).toHaveText("Maria B.");
  });

  test("Konto ohne Namen: leeres Feld mit Platzhalter, Menü ohne Namenszeile", async ({ page }) => {
    await open(page, new FakeProfile({ display_name: null, language: null }));
    await ready(page);
    await expect(page.getByLabel(DE.name)).toHaveValue("");
    await expect(page.getByLabel(DE.name)).toHaveAttribute("placeholder", "Dein Anzeigename");
    await page.getByRole("button", { name: DE.account }).click();
    await expect(page.locator("[data-account-menu] .menu-name")).toHaveCount(0);
    await expect(page.getByRole("link", { name: "Profil" })).toBeVisible();
  });

  test("leerer und zu langer Name werden am Feld gemeldet, nichts wird gesendet", async ({ page }) => {
    const fake = await open(page);
    await ready(page);
    const field = page.getByLabel(DE.name);

    await field.fill("   ");
    await page.getByRole("button", { name: DE.save, exact: true }).click();
    await expect(page.getByText(DE.required)).toBeVisible();
    await expect(field).toHaveAttribute("aria-invalid", "true");
    await expect(field).toBeFocused();

    // `fill` beachtet `maxlength`; die Prüfung soll auch für eingefügte oder programmatisch gesetzte Werte greifen.
    await field.evaluate((input: HTMLInputElement) => {
      input.value = "x".repeat(65);
      input.dispatchEvent(new Event("input", { bubbles: true }));
    });
    await page.getByRole("button", { name: DE.save, exact: true }).click();
    await expect(page.getByText(DE.tooLong)).toBeVisible();
    await expect(page.getByText(DE.required)).toHaveCount(0);
    expect(fake.updates).toEqual([]);

    await field.fill("x".repeat(70));
    await expect(field).toHaveValue("x".repeat(64));
    await expect(page.getByText(DE.tooLong)).toHaveCount(0);
    await page.getByRole("button", { name: DE.save, exact: true }).click();
    await expect(page.getByText(DE.saved)).toBeVisible();
    expect(fake.updates).toHaveLength(1);
  });

  test("Fehler des Servers zum Namen erscheinen am Feld", async ({ page }) => {
    const fake = await open(page);
    await ready(page);
    fake.nextUpdates.push(failWith(422, { code: "validation_error", params: { field: "display_name", reason: "too_long", max: "64" } }));
    await page.getByLabel(DE.name).fill("Maria B.");
    await page.getByRole("button", { name: DE.save, exact: true }).click();
    await expect(page.getByText(DE.tooLong)).toBeVisible();
    await expect(page.getByLabel(DE.name)).toHaveValue("Maria B.");

    fake.nextUpdates.push(failWith(422, { code: "validation_error", params: { field: "display_name", reason: "empty" } }));
    await page.getByRole("button", { name: DE.save, exact: true }).click();
    await expect(page.getByText(DE.required)).toBeVisible();
  });

  test("Speicherfehler lässt die Eingaben stehen, Wiederholen speichert", async ({ page }) => {
    const fake = await open(page);
    await ready(page);
    fake.nextUpdates.push(failWith(500, { code: "internal", params: {} }));
    await page.getByLabel(DE.name).fill("Maria B.");
    await page.getByLabel(DE.language).selectOption("en");
    await page.getByRole("button", { name: DE.save, exact: true }).click();
    await expect(page.getByRole("alert")).toContainText(DE.saveError);
    // Wireframe S30: Die Meldung steht zwischen Feldern und Button.
    const alertBox = (await page.getByRole("alert").boundingBox())!;
    expect(alertBox.y).toBeGreaterThan((await page.getByLabel(DE.language).boundingBox())!.y);
    expect(alertBox.y).toBeLessThan((await page.getByRole("button", { name: DE.save, exact: true }).boundingBox())!.y);
    await expect(page.getByLabel(DE.name)).toHaveValue("Maria B.");
    await expect(page.getByLabel(DE.language)).toHaveValue("en");
    await expect(page.getByRole("heading", { level: 1, name: DE.title })).toBeVisible();

    await page.getByRole("button", { name: DE.save, exact: true }).click();
    await expect(page.getByRole("heading", { level: 1, name: EN.title })).toBeVisible();
    await expect(page.getByRole("alert")).toHaveCount(0);
  });

  test("während des Speicherns sind Felder und Button gesperrt", async ({ page }) => {
    const fake = await open(page);
    await ready(page);
    let release: () => void = () => {};
    const gate = new Promise<void>((resolve) => (release = resolve));
    fake.nextUpdates.push(async (route) => {
      await gate;
      return route.fulfill({ json: { display_name: "Maria B.", language: null } });
    });
    await page.getByLabel(DE.name).fill("Maria B.");
    await page.getByRole("button", { name: DE.save, exact: true }).click();
    const busy = page.getByRole("button", { name: "Lädt …" });
    await expect(busy).toBeDisabled();
    await expect(busy).toHaveAttribute("aria-busy", "true");
    await expect(page.getByLabel(DE.name)).toBeDisabled();
    await expect(page.getByLabel(DE.language)).toBeDisabled();
    release();
    await expect(page.getByText(DE.saved)).toBeVisible();
    await expect(page.getByLabel(DE.name)).toBeEnabled();
  });

  test("Laden zeigt ein Skelett, nicht ladbar eine Meldung mit „Erneut versuchen“", async ({ page }) => {
    const fake = new FakeProfile();
    fake.loadHangs = true;
    await open(page, fake);
    await expect(page.getByRole("status").filter({ hasText: "Lädt …" })).toBeAttached();
    await expect(page.getByLabel(DE.name)).toHaveCount(0);

    const failing = new FakeProfile();
    failing.loadFails = true;
    const second = await page.context().newPage();
    await open(second, failing);
    await expect(second.getByRole("alert")).toContainText(DE.loadError);
    failing.loadFails = false;
    await second.getByRole("button", { name: DE.retry }).click();
    await expect(second.getByLabel(DE.name)).toHaveValue("Maria Becker");
    await expect(second.getByRole("heading", { level: 1, name: DE.title })).toBeFocused();
  });
});

test.describe("Sprache", () => {
  test("Wechsel wirkt sofort, bleibt nach Neuladen und in einer neuen Browsersitzung", async ({ page, browser }) => {
    const fake = await open(page);
    await ready(page);
    await page.getByLabel(DE.language).selectOption("en");
    await expect(page.getByRole("heading", { level: 1, name: DE.title })).toBeVisible();
    await page.getByRole("button", { name: DE.save, exact: true }).click();
    await expect(page.getByRole("heading", { level: 1, name: EN.title })).toBeVisible();
    await expect(page.getByText(EN.saved)).toBeVisible();
    await expect(page.locator("html")).toHaveAttribute("lang", "en");
    expect(fake.updates).toEqual([{ display_name: "Maria Becker", language: "en" }]);

    await page.reload();
    await ready(page, EN);
    await expect(page.getByLabel(EN.language)).toHaveValue("en");

    const fresh = await browser.newContext({ locale: "de-DE", timezoneId: "Europe/Berlin" });
    const other = await fresh.newPage();
    await open(other, fake, "/teams");
    await expect(other.getByRole("heading", { level: 1, name: "My teams" })).toBeVisible();
    await fresh.close();
  });

  test("„Browsersprache“ stellt die Browsersprache wieder her", async ({ page }) => {
    const fake = await open(page, new FakeProfile({ display_name: "Maria Becker", language: "en" }));
    await ready(page, EN);
    await page.getByLabel(EN.language).selectOption({ label: "Browser language" });
    await page.getByRole("button", { name: EN.save, exact: true }).click();
    await expect(page.getByRole("heading", { level: 1, name: DE.title })).toBeVisible();
    await expect(page.locator("html")).toHaveAttribute("lang", "de");
    expect(fake.profile.language).toBeNull();
  });

  test("gespeicherte Sprache gilt beim Start auf jeder Seite", async ({ page }) => {
    await open(page, new FakeProfile({ display_name: "Maria Becker", language: "en" }), "/teams");
    await expect(page.getByRole("heading", { level: 1, name: "My teams" })).toBeVisible();
    await expect(page.locator("html")).toHaveAttribute("lang", "en");
  });

  test("unbekannte Sprache und Ladefehler stören nicht und zeigen keinen Fehler", async ({ page }) => {
    await open(page, new FakeProfile({ display_name: "Maria Becker", language: "fr" }), "/teams");
    await expect(page.getByRole("heading", { level: 1, name: "Meine Teams" })).toBeVisible();
    await expect(page.locator("html")).toHaveAttribute("lang", "de");

    const failing = new FakeProfile();
    failing.loadFails = true;
    const second = await page.context().newPage();
    await open(second, failing, "/teams");
    await expect(second.getByRole("heading", { level: 1, name: "Meine Teams" })).toBeVisible();
    await expect(second.getByRole("alert")).toHaveCount(0);
  });
});

for (const width of WIDTHS) {
  test.describe(`Menü und Barrierefreiheit auf ${width} px`, () => {
    test.use({ viewport: { width, height: width === 320 ? 640 : 900 } });

    test("Eintrag „Profil“ ist per Tastatur erreichbar und aktiv markiert", async ({ page }) => {
      await open(page, new FakeProfile(), "/termine");
      await page.getByRole("button", { name: DE.account }).focus();
      await page.keyboard.press("Enter");
      const item = page.getByRole("link", { name: DE.title });
      await expect(item).toBeFocused();
      await expect(item).not.toHaveAttribute("aria-current");
      await page.keyboard.press("Enter");
      await expect(page).toHaveURL(/\/profil$/);
      await ready(page);

      await page.getByRole("button", { name: DE.account }).click();
      await expect(page.getByRole("link", { name: DE.title })).toHaveAttribute("aria-current", "page");
      await page.keyboard.press("Tab");
      await expect(page.getByRole("button", { name: DE.logout })).toBeFocused();
    });

    test("Formular per Tastatur: Tab-Reihenfolge, Enter im Namensfeld speichert", async ({ page }) => {
      const fake = await open(page);
      await ready(page);
      await page.getByLabel(DE.name).focus();
      await page.keyboard.press("Tab");
      await expect(page.getByLabel(DE.language)).toBeFocused();
      await page.keyboard.press("Tab");
      await expect(page.getByRole("button", { name: DE.save, exact: true })).toBeFocused();
      await page.getByLabel(DE.name).fill("Tastatur");
      await page.keyboard.press("Enter");
      await expect(page.getByText(DE.saved)).toBeVisible();
      expect(fake.updates).toEqual([{ display_name: "Tastatur", language: null }]);
    });

    test("axe: Speichern läuft", async ({ page }) => {
      const fake = await open(page);
      await ready(page);
      fake.nextUpdates.push(() => new Promise(() => {}));
      await page.getByRole("button", { name: DE.save, exact: true }).click();
      await expect(page.getByRole("button", { name: "Lädt …" })).toBeDisabled();
      await expectNoA11yViolations(page);
    });

    test("langer Name wird im Menü abgeschnitten und bleibt als Titel erhalten", async ({ page }) => {
      const long = "Maria Katharina Sophia Charlotte Elisabeth von Hohenlohe-Langenburg-Schillings";
      await open(page, new FakeProfile({ display_name: long, language: null }));
      await ready(page);
      await page.getByRole("button", { name: DE.account }).click();
      const name = page.locator("[data-account-menu] .menu-name");
      await expect(name).toHaveAttribute("title", long);
      const clipped = await name.evaluate((node) => node.scrollWidth > node.clientWidth && getComputedStyle(node).textOverflow === "ellipsis");
      expect(clipped).toBe(true);
      const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
      expect(overflow).toBeLessThanOrEqual(0);
    });

    for (const [lang, locale, text] of [
      ["Deutsch", "de-DE", DE],
      ["Englisch", "en-GB", EN],
    ] as const) {
      test.describe(lang, () => {
        test.use({ locale });

        test("axe: Profil, Fehler und geöffnetes Menü", async ({ page }) => {
          const fake = await open(page, new FakeProfile({ display_name: "Maria Becker", language: null }));
          await ready(page, text);
          await expectNoA11yViolations(page);

          await page.getByLabel(text.name).fill("   ");
          await page.getByRole("button", { name: text.save, exact: true }).click();
          await expect(page.getByLabel(text.name)).toHaveAttribute("aria-invalid", "true");
          await expectNoA11yViolations(page);

          await page.getByLabel(text.name).fill("Maria B.");
          await page.getByRole("button", { name: text.save, exact: true }).click();
          await expect(page.getByText(text.saved)).toBeVisible();
          await expectNoA11yViolations(page);

          fake.nextUpdates.push(failWith(500, { code: "internal", params: {} }));
          await page.getByRole("button", { name: text.save, exact: true }).click();
          await expect(page.getByRole("alert")).toBeVisible();
          await expectNoA11yViolations(page);

          await page.getByRole("button", { name: text.account }).click();
          await expect(page.locator("[data-account-menu]")).toBeVisible();
          await expectNoA11yViolations(page);
        });

        test("axe: Name zu lang, Konto ohne Namen, Sprache gewechselt; kein Überlauf", async ({ page }) => {
          const overflow = () => page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
          await open(page, new FakeProfile({ display_name: null, language: null }));
          await ready(page, text);
          await expect(page.getByLabel(text.name)).toHaveValue("");
          await expectNoA11yViolations(page);
          await page.getByRole("button", { name: text.account }).click();
          await expect(page.locator("[data-account-menu] .menu-name")).toHaveCount(0);
          await expectNoA11yViolations(page);
          await page.keyboard.press("Escape");

          await page.getByLabel(text.name).evaluate((input: HTMLInputElement) => {
            input.value = "Maria Katharina Sophia Charlotte Elisabeth von Hohenlohe-Langenburg-Schillingsfürst";
            input.dispatchEvent(new Event("input", { bubbles: true }));
          });
          await page.getByRole("button", { name: text.save, exact: true }).click();
          await expect(page.getByLabel(text.name)).toHaveAttribute("aria-invalid", "true");
          await expectNoA11yViolations(page);
          expect(await overflow()).toBeLessThanOrEqual(0);

          await page.getByLabel(text.name).fill("Maria B.");
          await page.getByLabel(text.language).selectOption(locale === "de-DE" ? "en" : "de");
          await page.getByRole("button", { name: text.save, exact: true }).click();
          await expect(page.getByRole("status").filter({ hasText: /Profil gespeichert|Profile saved/ })).toBeVisible();
          await expectNoA11yViolations(page);
          expect(await overflow()).toBeLessThanOrEqual(0);
        });

        test("axe: Laden und Profil nicht ladbar", async ({ page }) => {
          const hanging = new FakeProfile();
          hanging.loadHangs = true;
          await open(page, hanging);
          await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
          await expectNoA11yViolations(page);

          const failing = new FakeProfile();
          failing.loadFails = true;
          const second = await page.context().newPage();
          await second.setViewportSize({ width, height: 640 });
          await open(second, failing);
          await expect(second.getByRole("alert")).toBeVisible();
          await expectNoA11yViolations(second);
        });
      });
    }
  });
}

test.describe("Mit dem echten Server", () => {
  test.skip(({ browserName }) => browserName !== "chromium");

  // Der feste Test-Principal gehört allen Dateien; deshalb bleibt die Sprache hier bei `de` (wie die Locale des Browsers).
  test("Name und Sprache bleiben gespeichert", async ({ page, browser }) => {
    const name = `E2E ${Math.random().toString(36).slice(2, 8)}`;
    await mockSession(page, { authenticated: true });
    await page.goto("/profil");
    await ready(page);
    await page.getByLabel(DE.name).fill(name);
    await page.getByLabel(DE.language).selectOption("de");
    await page.getByRole("button", { name: DE.save, exact: true }).click();
    await expect(page.getByText(DE.saved)).toBeVisible();

    const fresh = await browser.newContext({ locale: "de-DE" });
    const other = await fresh.newPage();
    await mockSession(other, { authenticated: true });
    await other.goto("/profil");
    await expect(other.getByLabel(DE.name)).toHaveValue(name);
    await expect(other.getByLabel(DE.language)).toHaveValue("de");
    await other.getByRole("button", { name: DE.account }).click();
    await expect(other.locator("[data-account-menu] .menu-name")).toHaveText(name);
    await fresh.close();

    await page.getByLabel(DE.language).selectOption("");
    await page.getByRole("button", { name: DE.save, exact: true }).click();
    await expect(page.getByText(DE.saved)).toBeVisible();
  });
});
