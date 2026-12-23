import { expect, test, type Page } from "@playwright/test";
import { mockInstance, mockSession, TEXTS, type Locale } from "./support/auth";
import { expectNoA11yViolations } from "./support/axe";

const WIDTHS = [
  { name: "Handy", width: 320, height: 640 },
  { name: "Tablet", width: 768, height: 900 },
  { name: "Desktop", width: 1280, height: 800 },
] as const;

const NAV = {
  "de-DE": { main: "Hauptnavigation", appointments: "Termine", teams: "Teams", skip: "Zum Inhalt" },
  "en-GB": { main: "Main navigation", appointments: "Appointments", teams: "Teams", skip: "Skip to content" },
} as const;

async function signedIn(page: Page, path = "/") {
  await mockSession(page, { authenticated: true });
  await page.goto(path);
  await expect(page.getByRole("navigation")).toBeVisible();
}

async function noHorizontalScroll(page: Page) {
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  expect(overflow).toBeLessThanOrEqual(0);
}

for (const size of WIDTHS) {
  test.describe(`${size.name} (${size.width} px)`, () => {
    test.use({ viewport: { width: size.width, height: size.height } });
    const text = TEXTS["de-DE"];
    const nav = NAV["de-DE"];

    test("genau eine Hauptnavigation ist sichtbar, kein horizontales Scrollen", async ({ page }) => {
      await signedIn(page);
      await expect(page.getByRole("navigation", { name: nav.main })).toHaveCount(1);
      await noHorizontalScroll(page);
      await page.goto("/teams");
      await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
      await noHorizontalScroll(page);
    });

    test("Termine, Teams und Abmelden sind in höchstens zwei Klicks erreichbar", async ({ page }) => {
      await signedIn(page, "/teams");
      // Teams → Termine: ein Klick
      await page.getByRole("navigation", { name: nav.main }).getByRole("link", { name: nav.appointments }).click();
      await expect(page).toHaveURL(/\/termine$/);
      // Termine → Teams: ein Klick
      await page.getByRole("navigation", { name: nav.main }).getByRole("link", { name: nav.teams }).click();
      await expect(page).toHaveURL(/\/teams$/);
      // Konto öffnen und abmelden: zwei Klicks
      const logout = page.waitForRequest((request) => request.url().endsWith("/auth/logout") && request.method() === "POST");
      await page.route("**/auth/logout", (route) => route.fulfill({ status: 303, headers: { location: "/" } }));
      await page.getByRole("button", { name: text.account }).click();
      await page.getByRole("button", { name: text.logout }).click();
      await logout;
    });

    test("der aktive Bereich trägt aria-current und ist nicht nur farblich abgesetzt", async ({ page }) => {
      await signedIn(page, "/termine");
      const nav_ = page.getByRole("navigation", { name: nav.main });
      const appointments = nav_.getByRole("link", { name: nav.appointments });
      const teams = nav_.getByRole("link", { name: nav.teams });
      await expect(appointments).toHaveAttribute("aria-current", "page");
      await expect(teams).not.toHaveAttribute("aria-current");

      await teams.click();
      await expect(teams).toHaveAttribute("aria-current", "page");
      await expect(appointments).not.toHaveAttribute("aria-current");
      // Rahmen aus `border.nav-active` (2 px) an der Fläche des aktiven Punkts
      const shadow = await teams.evaluate((node) => {
        const target = node.querySelector(".bar-pill") ?? node;
        return getComputedStyle(target).boxShadow;
      });
      expect(shadow).toContain("inset");
      expect(shadow).toContain("2px");
    });

    test("das Konto-Menü bleibt im Bild", async ({ page }) => {
      await signedIn(page);
      await page.getByRole("button", { name: text.account }).click();
      const box = (await page.getByRole("button", { name: text.logout }).boundingBox())!;
      expect(box.x).toBeGreaterThanOrEqual(0);
      expect(box.y).toBeGreaterThanOrEqual(0);
      expect(box.x + box.width).toBeLessThanOrEqual(size.width);
      expect(box.y + box.height).toBeLessThanOrEqual(size.height);
    });

    test("die Leiste unten verdeckt den Seitenschluss nicht", async ({ page }) => {
      await signedIn(page, "/teams");
      const content = page.getByRole("main");
      const nav_ = page.getByRole("navigation", { name: nav.main });
      await page.evaluate(() => window.scrollTo(0, document.body.scrollHeight));
      const main = (await content.boundingBox())!;
      const bar = (await nav_.boundingBox())!;
      if (size.width < 768) expect(main.y + main.height).toBeLessThanOrEqual(bar.y);
      else expect(main.x).toBeGreaterThanOrEqual(bar.x + bar.width);
    });

    test("abgemeldet: nur Kopfzeile mit Logo und Anmelden, keine Navigation", async ({ page }) => {
      await mockSession(page, { authenticated: false });
      await page.goto("/unbekannt");
      const header = page.getByRole("banner");
      await expect(header.getByRole("link", { name: "Chronos" })).toBeVisible();
      await expect(header.getByRole("link", { name: text.login })).toBeVisible();
      await expect(page.getByRole("navigation")).toHaveCount(0);
      await noHorizontalScroll(page);
    });

    test("abgemeldet auf der Startseite: Anmelden steht einmal im Inhalt, nicht zusätzlich in der Kopfzeile", async ({ page }) => {
      await mockSession(page, { authenticated: false });
      await page.goto("/");
      await expect(page.getByRole("banner").getByRole("link", { name: "Chronos" })).toBeVisible();
      await expect(page.getByRole("banner").getByRole("link", { name: text.login })).toHaveCount(0);
      await expect(page.getByRole("main").getByRole("link", { name: text.login })).toBeVisible();
      await expect(page.getByRole("navigation")).toHaveCount(0);
      await noHorizontalScroll(page);
    });
  });
}

test.describe("Tastatur", () => {
  test.use({ viewport: { width: 1280, height: 800 } });
  const text = TEXTS["de-DE"];
  const nav = NAV["de-DE"];

  test("Tab-Reihenfolge: Sprunglink, Logo, Termine, Teams, Konto", async ({ page }) => {
    await signedIn(page);
    await page.keyboard.press("Tab");
    await expect(page.getByRole("link", { name: nav.skip })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("link", { name: "Chronos" })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("link", { name: nav.appointments, exact: true })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("link", { name: nav.teams, exact: true })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("button", { name: text.account })).toBeFocused();
  });

  test("Sprunglink setzt den Fokus auf den Inhalt", async ({ page }) => {
    await signedIn(page);
    await page.keyboard.press("Tab");
    await page.keyboard.press("Enter");
    await expect(page.getByRole("main")).toBeFocused();
  });

  test("Sprunglink ist auch abgemeldet der erste Tabstopp", async ({ page }) => {
    await mockSession(page, { authenticated: false });
    await page.goto("/");
    await expect(page.getByRole("banner")).toBeVisible();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("link", { name: nav.skip })).toBeFocused();
    await expect(page.getByRole("link", { name: nav.skip })).toBeInViewport();
  });

  test("Konto-Menü: Fokus auf den ersten Eintrag, Escape schließt und gibt den Fokus zurück", async ({ page }) => {
    await signedIn(page);
    const account = page.getByRole("button", { name: text.account });
    await account.focus();
    await page.keyboard.press("Enter");
    await expect(account).toHaveAttribute("aria-expanded", "true");
    await expect(page.getByRole("link", { name: "Profil" })).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(page.getByRole("button", { name: text.logout })).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(account).toHaveAttribute("aria-expanded", "false");
    await expect(account).toBeFocused();
    await expect(page.getByRole("button", { name: text.logout })).toHaveCount(0);
  });

  const ORDER = {
    320: ["skip", "logo", "account", "appointments", "teams"],
    768: ["skip", "logo", "appointments", "teams", "account"],
  } as const;
  for (const width of [320, 768] as const) {
    test(`Tab-Reihenfolge bei ${width} px`, async ({ page }) => {
      await page.setViewportSize({ width, height: 800 });
      await signedIn(page);
      const targets = {
        skip: page.getByRole("link", { name: nav.skip }),
        logo: page.getByRole("link", { name: "Chronos" }),
        appointments: page.getByRole("link", { name: nav.appointments, exact: true }),
        teams: page.getByRole("link", { name: nav.teams, exact: true }),
        account: page.getByRole("button", { name: text.account }),
      };
      for (const key of ORDER[width]) {
        await page.keyboard.press("Tab");
        await expect(targets[key]).toBeFocused();
      }
    });
  }

  for (const size of WIDTHS.filter((s) => s.width < 1280)) {
    test(`Konto-Menü bei ${size.width} px: Escape gibt den Fokus an den sichtbaren Auslöser zurück`, async ({ page }) => {
      await page.setViewportSize({ width: size.width, height: size.height });
      await signedIn(page);
      const account = page.getByRole("button", { name: text.account });
      await account.click();
      await expect(page.getByRole("link", { name: "Profil" })).toBeFocused();
      await page.keyboard.press("Escape");
      await expect(account).toBeFocused();
    });
  }

  test("das Menü liegt in einer Landmark", async ({ page }) => {
    await signedIn(page);
    await page.getByRole("button", { name: text.account }).click();
    await expect(page.getByRole("navigation", { name: nav.main }).getByRole("button", { name: text.logout })).toBeVisible();
  });
});

test("Staging-Band erscheint am Logo der Navigation", async ({ page }) => {
  await mockInstance(page, "staging");
  await signedIn(page);
  await expect(page.getByRole("navigation", { name: NAV["de-DE"].main }).getByText("Staging")).toBeVisible();
});

for (const locale of Object.keys(NAV) as Locale[]) {
  test.describe(`axe, ${locale}`, () => {
    test.use({ locale });
    const text = TEXTS[locale];

    for (const size of WIDTHS) {
      for (const scheme of ["light", "dark"] as const) {
        test(`${size.name}, ${scheme}: angemeldet, Menü offen, abgemeldet`, async ({ page }) => {
          await page.setViewportSize({ width: size.width, height: size.height });
          await page.emulateMedia({ colorScheme: scheme });

          await signedIn(page, "/teams");
          await expectNoA11yViolations(page);
          await page.getByRole("button", { name: text.account }).click();
          await expect(page.getByRole("button", { name: text.logout })).toBeVisible();
          await expectNoA11yViolations(page);

          await page.unroute("**/api/v1/session");
          await mockSession(page, { authenticated: false });
          await page.goto("/");
          await expect(page.getByRole("link", { name: text.login })).toBeVisible();
          await expectNoA11yViolations(page);
        });
      }
    }
  });
}
