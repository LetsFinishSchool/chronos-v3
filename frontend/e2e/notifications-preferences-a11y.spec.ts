import { expect, test, type Page } from "@playwright/test";
import { mockInstance, mockSession } from "./support/auth";
import { expectNoA11yViolations } from "./support/axe";
import { DEVICE_ENDPOINT, FakeTargets, mockPush, serverError, VAPID_KEY } from "./support/notifications";
import { FakeProfile } from "./support/profile";

const WIDTHS = [320, 768, 1280] as const;
const ADDRESS = "maria.becker@example.org";
const TOUCH_TARGET = 44;

function ready(): FakeTargets {
  const fake = new FakeTargets({ email: ADDRESS, confirmed: true });
  fake.subscriptions.set(DEVICE_ENDPOINT, "sub-1");
  return fake;
}

async function open(page: Page, fake = ready(), language: "de" | "en" = "de") {
  await mockSession(page, { authenticated: true });
  await mockInstance(page, null, VAPID_KEY);
  await mockPush(page);
  await new FakeProfile({ display_name: "Maria Becker", language }).install(page);
  await fake.install(page);
  await page.goto("/profil");
  await expect(page.getByRole("heading", { level: 2, name: language === "de" ? "Benachrichtigungen" : "Notifications" })).toBeVisible();
  return fake;
}

const title = (language: "de" | "en") => (language === "de" ? "Meldungen je Ereignis" : "Notifications per event");
const card = (page: Page, language: "de" | "en" = "de") =>
  page.locator("article", { has: page.getByRole("heading", { level: 3, name: title(language) }) });

async function expectFitsViewport(page: Page) {
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  expect(overflow).toBeLessThanOrEqual(0);
  const outside = await page.evaluate(() => {
    const width = document.documentElement.clientWidth;
    return [...document.querySelectorAll("article button, article input, article label, article li")]
      .filter((node) => {
        const box = node.getBoundingClientRect();
        return box.width > 1 && (box.left < 0 || box.right > width);
      })
      .map((node) => node.getAttribute("aria-label") ?? node.textContent?.trim() ?? node.tagName);
  });
  expect(outside).toEqual([]);
}

for (const width of WIDTHS) {
  test.describe(`Meldungen je Ereignis auf ${width} px`, () => {
    test.use({ viewport: { width, height: width === 320 ? 640 : 900 } });

    test("axe und Maße: normal, einzelne Kanäle aus, beide aus mit Hinweis, gespeichert", async ({ page }) => {
      // Mehrere Zustände mit je einem axe-Lauf: unter Last reichen 30 s nicht.
      test.slow();
      const fake = await open(page);
      await expectNoA11yViolations(page);
      await expectFitsViewport(page);

      await page.getByRole("checkbox", { name: "E-Mail: Termin geändert oder verschoben" }).uncheck();
      await expect(card(page).getByText("Gespeichert", { exact: true })).toBeVisible();
      await expectNoA11yViolations(page);
      await expectFitsViewport(page);

      await page.getByRole("checkbox", { name: "Web Push: Termin geändert oder verschoben" }).uncheck();
      await expect(card(page).getByText("Du bekommst keine Meldung zu diesem Ereignis.")).toBeVisible();
      await expectNoA11yViolations(page);
      await expectFitsViewport(page);
      expect(fake.preferences.setsOf()).toHaveLength(2);
    });

    test("axe und Maße: Kanal ohne Ziel (Push, E-Mail, beide)", async ({ page }) => {
      // Mehrere Zustände mit je einem axe-Lauf: unter Last reichen 30 s nicht.
      test.slow();
      const fake = await open(page, new FakeTargets({ email: ADDRESS, confirmed: true }));
      await expect(card(page).getByText("Web Push ist noch auf keinem deiner Geräte")).toBeVisible();
      await expectNoA11yViolations(page);
      await expectFitsViewport(page);

      const unconfirmed = new FakeTargets({ email: ADDRESS, confirmed: false });
      unconfirmed.subscriptions.set(DEVICE_ENDPOINT, "sub-1");
      await page.unrouteAll();
      await open(page, unconfirmed);
      await expect(card(page).getByText("Für E-Mail fehlt eine bestätigte Adresse.")).toBeVisible();
      await expectNoA11yViolations(page);
      await expectFitsViewport(page);

      await page.unrouteAll();
      await open(page, new FakeTargets());
      await expect(card(page).getByText("Weder Web Push noch E-Mail sind eingerichtet.")).toBeVisible();
      await expectNoA11yViolations(page);
      await expectFitsViewport(page);
      expect(fake.preferences.setsOf()).toHaveLength(0);
    });

    test("axe und Maße: Speichern läuft und Speichern fehlgeschlagen", async ({ page }) => {
      // Mehrere Zustände mit je einem axe-Lauf: unter Last reichen 30 s nicht.
      test.slow();
      const fake = await open(page);
      let release!: () => void;
      const held = new Promise<void>((resolve) => (release = resolve));
      fake.preferences.failNext("notification_preference.set", async (route) => {
        await held;
        await route.fulfill({ json: { event: "appointment.cancelled", channel: "push", enabled: false } });
      });
      await page.getByRole("checkbox", { name: "Web Push: Termin abgesagt" }).uncheck({ noWaitAfter: true });
      await expect(card(page).getByText("Speichert …")).toBeVisible();
      await expectNoA11yViolations(page);
      await expectFitsViewport(page);
      release();
      await expect(card(page).getByText("Gespeichert", { exact: true })).toBeVisible();

      fake.preferences.failNext("notification_preference.set", serverError);
      await page.getByRole("checkbox", { name: "E-Mail: Termin abgesagt" }).click();
      await expect(card(page).getByRole("alert")).toBeVisible();
      await expectNoA11yViolations(page);
      await expectFitsViewport(page);
    });

    test("axe und Maße: Laden, Ladefehler, ohne Ereignisart, unbekannte Ereignisart", async ({ page }) => {
      // Mehrere Zustände mit je einem axe-Lauf: unter Last reichen 30 s nicht.
      test.slow();
      const loading = ready();
      loading.preferences.loadHangs = true;
      await open(page, loading);
      await expect(card(page).locator("[aria-busy=true]")).toHaveCount(1);
      await expectNoA11yViolations(page);
      await expectFitsViewport(page);

      const failing = ready();
      failing.preferences.loadFails = true;
      await page.unrouteAll();
      await open(page, failing);
      await expect(card(page).getByRole("alert")).toBeVisible();
      await expectNoA11yViolations(page);
      await expectFitsViewport(page);

      const empty = ready();
      empty.preferences.events = [];
      await page.unrouteAll();
      await open(page, empty);
      await expect(card(page).getByText("Es gibt noch keine Ereignisse")).toBeVisible();
      await expectNoA11yViolations(page);

      const unknown = ready();
      unknown.preferences.events = ["message.posted", "appointment.reminder_before_start_with_a_very_long_name", "appointment.created"];
      await page.unrouteAll();
      await open(page, unknown);
      await expect(card(page).getByText("message.posted", { exact: true })).toBeVisible();
      await expectNoA11yViolations(page);
      await expectFitsViewport(page);
    });

    test("axe und Maße auf Englisch", async ({ page }) => {
      // Mehrere Zustände mit je einem axe-Lauf: unter Last reichen 30 s nicht.
      test.slow();
      const fake = await open(page, new FakeTargets(), "en");
      await expect(card(page, "en").getByText("Neither web push nor email is set up.")).toBeVisible();
      await page.getByRole("checkbox", { name: "Email: Appointment cancelled" }).uncheck();
      await expect(card(page, "en").getByText("Saved", { exact: true })).toBeVisible();
      await expectNoA11yViolations(page);
      await expectFitsViewport(page);
      expect(fake.preferences.setsOf()).toHaveLength(1);
    });

    test("Anordnung: Blöcke mit 44 px hohen Zeilen auf 320 px, ab Tablet Tabelle mit Kästchen in einer Reihe", async ({ page }) => {
      await open(page);
      const push = await page.getByRole("checkbox", { name: "Web Push: Termin abgesagt" }).boundingBox();
      const email = await page.getByRole("checkbox", { name: "E-Mail: Termin abgesagt" }).boundingBox();
      expect(push && email).toBeTruthy();
      if (width === 320) {
        expect(email!.y).toBeGreaterThan(push!.y);
        for (const channel of ["Web Push", "E-Mail"]) {
          const label = await card(page).locator("label", { hasText: new RegExp(`^${channel}$`) }).first().boundingBox();
          expect(label!.height).toBeGreaterThanOrEqual(TOUCH_TARGET);
        }
      } else {
        expect(email!.y).toBeCloseTo(push!.y, 0);
        expect(email!.x).toBeGreaterThan(push!.x);
        expect(push!.width).toBeGreaterThanOrEqual(24);
      }
    });
  });
}
