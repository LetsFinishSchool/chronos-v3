import { expect, test, type Page } from "@playwright/test";
import { mockSession, stayOnPageAtLogin, TEXTS, type Locale } from "./support/auth";
import { expectNoA11yViolations } from "./support/axe";

const LOCALES = Object.keys(TEXTS) as Locale[];

async function noHorizontalScroll(page: Page) {
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  expect(overflow).toBeLessThanOrEqual(0);
}

test.describe("Deutsch", () => {
  test.use({ locale: "de-DE" });
  const text = TEXTS["de-DE"];

  test("abgemeldet: „Anmelden“ führt zur Anmeldung mit dem aktuellen Pfad, kein Menü", async ({ page }) => {
    await mockSession(page, { authenticated: false });
    await page.goto("/");

    const login = page.getByRole("link", { name: text.login });
    await expect(login).toBeVisible();
    await expect(login).toHaveAttribute("href", "/auth/login?return_to=%2F");
    await expect(page.getByRole("button", { name: text.account })).toHaveCount(0);
    await expect(page.getByRole("button", { name: text.logout })).toHaveCount(0);
  });

  test("angemeldet: Menü „Konto“ mit „Abmelden“, kein „Anmelden“", async ({ page }) => {
    await mockSession(page, { authenticated: true });
    await page.goto("/");

    const account = page.getByRole("button", { name: text.account });
    await expect(account).toBeVisible();
    await expect(account).toHaveAttribute("aria-expanded", "false");
    await expect(page.getByRole("link", { name: text.login })).toHaveCount(0);
    await expect(page.getByRole("button", { name: text.logout })).toHaveCount(0);

    await account.click();
    await expect(account).toHaveAttribute("aria-expanded", "true");
    await expect(page.getByRole("button", { name: text.logout })).toBeVisible();
  });

  test("„Abmelden“ sendet POST /auth/logout; danach „Sitzung beendet“", async ({ page }) => {
    const session = { authenticated: true };
    await mockSession(page, session);
    const logouts: { method: string; origin: string | undefined }[] = [];
    await page.route("**/auth/logout", async (route) => {
      const request = route.request();
      logouts.push({ method: request.method(), origin: request.headers()["origin"] });
      session.authenticated = false;
      await route.fulfill({ status: 303, headers: { location: "/" } });
    });
    await page.goto("/");

    await page.getByRole("button", { name: text.account }).click();
    await page.getByRole("button", { name: text.logout }).click();

    await expect(page.getByRole("status").filter({ hasText: text.signedOut })).toBeVisible();
    await expect(page.getByRole("link", { name: text.relogin })).toBeVisible();
    expect(logouts).toHaveLength(1);
    expect(logouts[0]!.method).toBe("POST");
    // Der Browser setzt den Origin-Kopf beim Formular von selbst; der Server prüft ihn (CSRF).
    expect(logouts[0]!.origin).toBe(new URL(page.url()).origin);
  });

  for (const [reason, message, role] of [
    ["failed", text.failed, "alert"],
    ["denied", text.denied, "alert"],
  ] as const) {
    test(`/?login=${reason}: Meldung mit Rolle ${role}, Fokus darauf, „Erneut anmelden“ ohne die Meldung im Rückkehrpfad`, async ({ page }) => {
      await mockSession(page, { authenticated: false });
      await page.goto(`/?login=${reason}`);

      const alert = page.getByRole("alert");
      await expect(alert).toHaveText(message);
      await expect(alert).toBeFocused();
      await expect(page.getByRole("link", { name: text.relogin })).toHaveAttribute("href", "/auth/login?return_to=%2F");
      // „Anmelden“ steht nur noch in der Kopfzeile, im Inhalt bleibt „Erneut anmelden“.
      await expect(page.getByRole("main").getByRole("link", { name: text.login, exact: true })).toHaveCount(0);
    });
  }

  test("/?login=unbekannt zeigt keine Meldung", async ({ page }) => {
    await mockSession(page, { authenticated: false });
    await page.goto("/?login=other");
    await expect(page.getByRole("alert")).toHaveCount(0);
    await expect(page.getByRole("link", { name: text.login })).toBeVisible();
  });

  test("Klick auf „Anmelden“ ruft /auth/login mit dem Rückkehrpfad auf und zeigt „Weiterleitung“", async ({ page }) => {
    await mockSession(page, { authenticated: false });
    const requests = await stayOnPageAtLogin(page);
    await page.goto("/");

    await page.getByRole("link", { name: text.login }).click();

    await expect(page.getByRole("status").filter({ hasText: text.redirecting })).toBeVisible();
    await expect.poll(() => requests).toEqual(["/auth/login?return_to=%2F"]);
  });

  test("per Tastatur: Menü öffnen, „Abmelden“ erreichen, mit Escape schließen und Fokus zurückgeben", async ({ page }) => {
    await mockSession(page, { authenticated: true });
    await page.goto("/");
    const account = page.getByRole("button", { name: text.account });
    await expect(account).toBeVisible();

    await account.focus();
    await page.keyboard.press("Enter");
    await expect(account).toHaveAttribute("aria-expanded", "true");
    // Beim Öffnen liegt der Fokus auf dem ersten Eintrag („Profil“), „Abmelden“ folgt.
    await expect(page.getByRole("link", { name: "Profil" })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("button", { name: text.logout })).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(account).toHaveAttribute("aria-expanded", "false");
    await expect(account).toBeFocused();
  });

  test("per Tastatur: „Abmelden“ mit Enter löst POST /auth/logout aus", async ({ page }) => {
    await mockSession(page, { authenticated: true });
    const logout = page.waitForRequest((request) => request.url().endsWith("/auth/logout") && request.method() === "POST");
    await page.route("**/auth/logout", (route) => route.fulfill({ status: 303, headers: { location: "/" } }));
    await page.goto("/");
    await expect(page.getByRole("button", { name: text.account })).toBeVisible();

    await page.getByRole("button", { name: text.account }).focus();
    await page.keyboard.press("Enter");
    await expect(page.getByRole("link", { name: "Profil" })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("button", { name: text.logout })).toBeFocused();
    await page.keyboard.press("Enter");

    await logout;
  });

  test("ein Klick außerhalb schließt das Menü", async ({ page }) => {
    await mockSession(page, { authenticated: true });
    await page.goto("/");
    await page.getByRole("button", { name: text.account }).click();
    await page.getByRole("heading", { level: 1 }).click();
    await expect(page.getByRole("button", { name: text.logout })).toHaveCount(0);
  });

  test("Bedienelemente sind mindestens 24 × 24 px groß", async ({ page }) => {
    await mockSession(page, { authenticated: true });
    await page.goto("/");
    const account = page.getByRole("button", { name: text.account });
    await account.click();
    for (const target of [account, page.getByRole("button", { name: text.logout })]) {
      const box = (await target.boundingBox())!;
      expect(box.width).toBeGreaterThanOrEqual(24);
      expect(box.height).toBeGreaterThanOrEqual(24);
    }

    await mockSession(page, { authenticated: false });
    await page.reload();
    const box = (await page.getByRole("link", { name: text.login }).boundingBox())!;
    expect(box.width).toBeGreaterThanOrEqual(24);
    expect(box.height).toBeGreaterThanOrEqual(24);
  });
});

for (const locale of LOCALES) {
  test.describe(`Zustände aus dem Wireframe, ${locale}`, () => {
    test.use({ locale });
    const text = TEXTS[locale];

    const states: { name: string; open: (page: Page) => Promise<void>; ready: (page: Page) => Promise<void> }[] = [
      {
        name: "abgemeldet",
        open: async (page) => {
          await mockSession(page, { authenticated: false });
          await page.goto("/");
        },
        ready: (page) => expect(page.getByRole("link", { name: text.login })).toBeVisible(),
      },
      {
        name: "angemeldet",
        open: async (page) => {
          await mockSession(page, { authenticated: true });
          await page.goto("/");
        },
        ready: (page) => expect(page.getByRole("button", { name: text.account })).toBeVisible(),
      },
      {
        name: "Menü geöffnet",
        open: async (page) => {
          await mockSession(page, { authenticated: true });
          await page.goto("/");
          await page.getByRole("button", { name: text.account }).click();
        },
        ready: (page) => expect(page.getByRole("button", { name: text.logout })).toBeVisible(),
      },
      {
        name: "Anmeldung fehlgeschlagen",
        open: async (page) => {
          await mockSession(page, { authenticated: false });
          await page.goto("/?login=failed");
        },
        ready: (page) => expect(page.getByRole("alert")).toHaveText(text.failed),
      },
      {
        name: "Anmeldung abgelehnt",
        open: async (page) => {
          await mockSession(page, { authenticated: false });
          await page.goto("/?login=denied");
        },
        ready: (page) => expect(page.getByRole("alert")).toHaveText(text.denied),
      },
      {
        name: "Sitzung beendet",
        open: async (page) => {
          await mockSession(page, { authenticated: false });
          await page.addInitScript(() => sessionStorage.setItem("chronos.signed-out", "1"));
          await page.goto("/");
        },
        ready: (page) => expect(page.getByRole("status").filter({ hasText: text.signedOut })).toBeVisible(),
      },
      {
        name: "Weiterleitung",
        open: async (page) => {
          await mockSession(page, { authenticated: false });
          await stayOnPageAtLogin(page);
          await page.goto("/");
          await page.getByRole("link", { name: text.login }).click();
        },
        ready: (page) => expect(page.getByRole("status").filter({ hasText: text.redirecting })).toBeVisible(),
      },
    ];

    for (const state of states) {
      test(`${state.name}: axe ohne Verstöße`, async ({ page }) => {
        await state.open(page);
        await state.ready(page);
        await expectNoA11yViolations(page);
      });

      test(`${state.name}: ab 320 px ohne horizontales Scrollen, axe ohne Verstöße`, async ({ page }) => {
        await page.setViewportSize({ width: 320, height: 640 });
        await state.open(page);
        await state.ready(page);
        await noHorizontalScroll(page);
        await expectNoA11yViolations(page);
      });
    }
  });
}
