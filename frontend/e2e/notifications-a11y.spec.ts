import { expect, test, type Page } from "@playwright/test";
import { mockInstance, mockSession } from "./support/auth";
import { expectNoA11yViolations } from "./support/axe";
import { DEVICE_ENDPOINT, FakeTargets, mockPush, serverError, validation, VAPID_KEY, type PushMock } from "./support/notifications";
import { FakeProfile } from "./support/profile";

const WIDTHS = [320, 768, 1280] as const;
const ADDRESS = "maria.becker@example.org";

async function open(page: Page, fake = new FakeTargets(), push: PushMock = {}, language: "de" | "en" = "de") {
  await mockSession(page, { authenticated: true });
  await mockInstance(page, null, VAPID_KEY);
  await mockPush(page, push);
  await new FakeProfile({ display_name: "Maria Becker", language: null }).install(page);
  await fake.install(page);
  await page.goto("/profil");
  await expect(page.getByRole("heading", { level: 2, name: language === "de" ? "Benachrichtigungen" : "Notifications" })).toBeVisible();
  return fake;
}

async function expectFitsViewport(page: Page) {
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  expect(overflow).toBeLessThanOrEqual(0);
  const outside = await page.evaluate(() => {
    const width = document.documentElement.clientWidth;
    return [...document.querySelectorAll("article button, article input, article a")]
      .filter((node) => {
        const box = node.getBoundingClientRect();
        return box.width > 0 && (box.left < 0 || box.right > width);
      })
      .map((node) => node.textContent?.trim() || node.tagName);
  });
  expect(outside).toEqual([]);
}

for (const width of WIDTHS) {
  test.describe(`Benachrichtigungen auf ${width} px`, () => {
    test.use({ viewport: { width, height: width === 320 ? 640 : 900 } });

    test("axe und Maße: E-Mail leer, Eingabefehler, ausstehend mit Meldung, bestätigt mit Hinweis", async ({ page }) => {
      const fake = await open(page);
      await expectNoA11yViolations(page);
      await expectFitsViewport(page);

      await page.getByLabel("E-Mail-Adresse").fill("maria.becker@");
      await page.getByRole("button", { name: "Adresse speichern" }).click();
      await expect(page.getByText("Gib eine gültige E-Mail-Adresse ein.")).toBeVisible();
      await expectNoA11yViolations(page);
      await expectFitsViewport(page);

      await page.getByLabel("E-Mail-Adresse").fill(ADDRESS);
      await page.getByRole("button", { name: "Adresse speichern" }).click();
      await expect(page.getByRole("button", { name: "Erneut senden" })).toBeVisible();
      await page.getByRole("button", { name: "Erneut senden" }).click();
      await expect(page.getByText("Wir haben die Mail erneut geschickt.")).toBeVisible();
      await expectNoA11yViolations(page);
      await expectFitsViewport(page);

      fake.confirmed = true;
      await page.reload();
      await page.getByLabel("E-Mail-Adresse").fill("maria@example.com");
      await expect(page.getByText("Die neue Adresse gilt erst")).toBeVisible();
      await expectNoA11yViolations(page);
      await expectFitsViewport(page);
    });

    test("axe und Maße: Meldungen bei Fehlern (Speichern, Senden, Mail-Grenze)", async ({ page }) => {
      const fake = await open(page, new FakeTargets({ email: ADDRESS }));
      fake.failNext("person.request_email_confirmation", serverError);
      await page.getByRole("button", { name: "Erneut senden" }).click();
      await expect(page.getByRole("alert")).toBeVisible();
      await expectNoA11yViolations(page);
      fake.failNext("person.request_email_confirmation", validation("email", "rate_limited", { max: "5" }));
      await page.getByRole("button", { name: "Erneut senden" }).click();
      await expect(page.getByText("Du hast zu viele Mails angefordert.")).toBeVisible();
      await expectNoA11yViolations(page);
      await expectFitsViewport(page);
    });

    test("axe und Maße: Dialoge zum Entfernen", async ({ page }) => {
      const fake = new FakeTargets({ email: ADDRESS });
      fake.subscriptions.set(DEVICE_ENDPOINT, "sub-1");
      await open(page, fake, { subscribed: true });

      await page.getByRole("button", { name: "Adresse entfernen" }).click();
      const dialog = page.getByRole("dialog", { name: "Adresse entfernen?" });
      await expect(dialog).toBeVisible();
      await expectNoA11yViolations(page);
      const box = (await dialog.boundingBox())!;
      expect(box.x).toBeGreaterThanOrEqual(0);
      expect(box.x + box.width).toBeLessThanOrEqual(width);
      fake.failNext("person.clear_email", serverError);
      await dialog.getByRole("button", { name: "Adresse entfernen" }).click();
      await expect(dialog.getByRole("alert")).toBeVisible();
      await expectNoA11yViolations(page);
      await page.keyboard.press("Escape");
      await expect(dialog).toBeHidden();

      await page.getByRole("button", { name: "Gerät entfernen" }).click();
      const device = page.getByRole("dialog", { name: "Gerät entfernen?" });
      await expect(device).toBeVisible();
      await expectNoA11yViolations(page);
      fake.failNext("push_subscription.remove", serverError);
      await device.getByRole("button", { name: "Gerät entfernen" }).click();
      await expect(device.getByRole("alert")).toBeVisible();
      await expectNoA11yViolations(page);
    });

    for (const [name, push] of [
      ["aus", {}],
      ["aktiv", { subscribed: true }],
      ["verweigert", { permission: "denied" }],
      ["nicht unterstützt", { supported: false }],
      ["iOS ohne installierte App", { supported: false, ios: { standalone: false } }],
    ] as [string, PushMock][]) {
      test(`axe und Maße: Push ${name}`, async ({ page }) => {
        const fake = new FakeTargets();
        if (push.subscribed) fake.subscriptions.set(DEVICE_ENDPOINT, "sub-1");
        await open(page, fake, push);
        await expect(page.getByRole("heading", { level: 3, name: "Push auf diesem Gerät" })).toBeVisible();
        await expect(page.getByRole("region", { name: "Benachrichtigungen" }).locator("[aria-busy=true]")).toHaveCount(0);
        await expectNoA11yViolations(page);
        await expectFitsViewport(page);
      });
    }

    test("axe und Maße: Push-Fehler und Abschnitt lädt oder ist nicht ladbar", async ({ page }) => {
      await open(page, new FakeTargets(), { subscribeFails: true });
      await page.getByRole("button", { name: "Auf diesem Gerät aktivieren" }).click();
      await expect(page.getByRole("alert")).toBeVisible();
      await expectNoA11yViolations(page);
      await expectFitsViewport(page);

      const hanging = new FakeTargets();
      hanging.loadHangs = true;
      const second = await page.context().newPage();
      await mockSession(second, { authenticated: true });
      await mockPush(second);
      await new FakeProfile().install(second);
      await hanging.install(second);
      await second.goto("/profil");
      await expect(second.getByRole("heading", { level: 2, name: "Benachrichtigungen" })).toBeVisible();
      await expect(second.getByRole("region", { name: "Benachrichtigungen" }).locator("[aria-busy=true]")).toBeAttached();
      await expectNoA11yViolations(second);
      await expectFitsViewport(second);

      const failing = new FakeTargets();
      failing.loadFails = true;
      const third = await page.context().newPage();
      await open(third, failing);
      await expect(third.getByRole("alert")).toContainText("Die Benachrichtigungen konnten nicht geladen werden.");
      await expectNoA11yViolations(third);
      await expectFitsViewport(third);
    });

    test("Fokusreihenfolge: Feld, Erneut senden, Entfernen, dann Push", async ({ page }) => {
      await open(page, new FakeTargets({ email: ADDRESS }));
      await page.getByLabel("E-Mail-Adresse").focus();
      await page.keyboard.press("Tab");
      await expect(page.getByRole("button", { name: "Erneut senden" })).toBeFocused();
      await page.keyboard.press("Tab");
      await expect(page.getByRole("button", { name: "Adresse entfernen" })).toBeFocused();
      await page.keyboard.press("Tab");
      await expect(page.getByRole("button", { name: "Auf diesem Gerät aktivieren" })).toBeFocused();
    });

    test("Fokusreihenfolge im Dialog: Abbrechen zuerst, Fokus bleibt im Dialog", async ({ page }) => {
      await open(page, new FakeTargets({ email: ADDRESS }));
      await page.getByRole("button", { name: "Adresse entfernen" }).click();
      const dialog = page.getByRole("dialog");
      await expect(dialog.getByRole("button", { name: "Abbrechen" })).toBeFocused();
      // Hinter dem letzten Element geht der Fokus an die Browser-Oberfläche (Body), nie auf die Seite dahinter.
      for (let i = 0; i < 6; i++) {
        await page.keyboard.press("Tab");
        expect(await page.evaluate(() => !!document.activeElement?.closest("dialog") || document.activeElement === document.body)).toBe(true);
      }
    });
  });
}

test.describe("Englisch", () => {
  test.use({ locale: "en-GB" });

  test("alle Texte des Abschnitts sind englisch", async ({ page }) => {
    const fake = await open(page, new FakeTargets(), {}, "en");
    await expect(page.getByRole("heading", { level: 3, name: "Email address" })).toBeVisible();
    await expect(page.getByText("No address", { exact: true })).toBeVisible();
    await expect(page.getByRole("button", { name: "Save address" })).toBeDisabled();
    await expect(page.getByRole("heading", { level: 3, name: "Push on this device" })).toBeVisible();
    await expect(page.getByRole("button", { name: "Turn on for this device" })).toBeVisible();

    await page.getByLabel("Email address").fill("maria.becker@");
    await page.getByRole("button", { name: "Save address" }).click();
    await expect(page.getByText("Enter a valid email address.")).toBeVisible();
    await page.getByLabel("Email address").fill(ADDRESS);
    await page.getByRole("button", { name: "Save address" }).click();
    await expect(page.getByText("Confirmation pending", { exact: true })).toBeVisible();
    await expect(page.getByText(`We sent an email to ${ADDRESS}.`)).toBeVisible();
    await page.getByRole("button", { name: "Send again" }).click();
    await expect(page.getByText("We sent the email again.")).toBeVisible();
    await page.getByRole("button", { name: "Remove address" }).click();
    await expect(page.getByRole("dialog", { name: "Remove address?" })).toBeVisible();
    await expectNoA11yViolations(page);
    expect(fake.callsOf("person.set_email")).toHaveLength(1);
  });
});
