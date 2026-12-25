import { expect, test, type Page, type Route } from "@playwright/test";
import { appointmentEntry } from "./support/appointment-entries";
import { mockSession } from "./support/auth";
import { expectNoA11yViolations } from "./support/axe";
import { entry } from "./support/teams";

const LIST = "**/api/v1/operations/team.list";
const CREATE = "**/api/v1/operations/team.create";
const APPOINTMENTS = "**/api/v1/operations/appointment.list";

const TEXTS = {
  "de-DE": {
    title: "Startseite",
    documentTitle: "Startseite – Chronos",
    next: "Als Nächstes",
    allAppointments: "Alle Termine",
    nextError: "Der nächste Termin konnte nicht geladen werden.",
    noAppointments: "Noch keine Termine",
    noAppointmentsText: "Sobald dein Team Termine plant, siehst du hier, was als Nächstes ansteht.",
    teams: "Meine Teams",
    all: "Alle Teams",
    empty: "Du bist noch in keinem Team.",
    createFirst: "Erstes Team anlegen",
    error: "Die Teams konnten nicht geladen werden.",
    retry: "Erneut versuchen",
    loading: "Lädt …",
    claim: "Termine im Leitungsteam planen und Rückmeldungen einholen.",
  },
  "en-GB": {
    title: "Home",
    documentTitle: "Home – Chronos",
    next: "Up next",
    allAppointments: "All appointments",
    nextError: "The next appointment could not be loaded.",
    noAppointments: "No appointments yet",
    noAppointmentsText: "As soon as your team plans appointments, you will see here what is coming up next.",
    teams: "My teams",
    all: "All teams",
    empty: "You are not in any team yet.",
    createFirst: "Create your first team",
    error: "The teams could not be loaded.",
    retry: "Try again",
    loading: "Loading …",
    claim: "Plan appointments with your leadership team and collect responses.",
  },
} as const;

type Locale = keyof typeof TEXTS;
type State = "loading" | "empty" | "error" | "filled";
/** Antwort von `appointment.list`: ein Zustand oder die kommenden Termine. */
type Next = "loading" | "error" | ReturnType<typeof appointmentEntry>[];

const FIVE = [entry(1, "Technik"), entry(2, "Jugendkreis"), entry(3, "ärzte"), entry(4, "Kasse"), entry(5, "Küche")];

function json(route: Route, body: unknown, status = 200) {
  return route.fulfill({ status, contentType: "application/json", body: JSON.stringify(body) });
}

async function showHome(page: Page, state: State, teams = FIVE, next: Next = []) {
  await mockSession(page, { authenticated: true });
  await page.route(APPOINTMENTS, (route) => {
    if (next === "loading") return;
    if (next === "error") return json(route, { code: "internal", params: {} }, 500);
    return json(route, { appointments: next, truncated: false });
  });
  await page.route(LIST, (route) => {
    switch (state) {
      case "loading":
        return;
      case "empty":
        return json(route, { teams: [] });
      case "error":
        return json(route, { code: "internal", params: {} }, 500);
      case "filled":
        return json(route, { teams });
    }
  });
  await page.goto("/");
}

async function noHorizontalScroll(page: Page) {
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  expect(overflow).toBeLessThanOrEqual(0);
}

test.describe("Startseite für Angemeldete", () => {
  const text = TEXTS["de-DE"];

  test("Überschrift „Startseite“, „Als Nächstes“ ohne Termin mit Hinweis, kein Claim, kein „Anmelden“", async ({ page }) => {
    await showHome(page, "filled");
    await expect(page.getByRole("heading", { level: 1, name: text.title })).toBeVisible();
    await expect(page.getByRole("heading", { level: 2, name: text.next })).toBeVisible();
    await expect(page.getByText(text.noAppointments)).toBeVisible();
    await expect(page.getByText(text.noAppointmentsText)).toBeVisible();
    await expect(page.getByText(text.claim)).toHaveCount(0);
    await expect(page.getByRole("link", { name: "Anmelden" })).toHaveCount(0);
    await expect(page).toHaveTitle(text.documentTitle);
  });

  test("gefüllt: höchstens vier Teams als Kacheln mit Initiale und Name, Link „Alle Teams“", async ({ page }) => {
    await showHome(page, "filled");
    const tiles = page.getByRole("main").getByRole("list").getByRole("link");
    await expect(tiles).toHaveCount(4);
    // Die Initiale ist dekorativ (`aria-hidden`), der zugängliche Name ist der Teamname.
    await expect(tiles.nth(0)).toHaveAccessibleName("Technik");
    await expect(tiles.nth(0).locator(".avatar")).toHaveText("T");
    await expect(tiles.nth(2)).toHaveAccessibleName("ärzte");
    await expect(tiles.nth(2).locator(".avatar")).toHaveText("Ä");
    for (const tile of await tiles.all()) await expect(tile).toHaveAttribute("href", "/teams");
    await expect(page.getByText("Küche")).toHaveCount(0);
    await expect(page.getByRole("link", { name: text.all })).toHaveAttribute("href", "/teams");
  });

  test("Oberteams ohne Mitgliedschaft erscheinen nicht als Kachel", async ({ page }) => {
    await showHome(page, "filled", [entry(1, "Gemeinde", null, false), entry(2, "Jugend", 1)]);
    const tiles = page.getByRole("main").getByRole("list").getByRole("link");
    await expect(tiles).toHaveCount(1);
    await expect(tiles.first()).toHaveAccessibleName("Jugend");
  });

  test("Kacheln: ein Team genügt, Name bricht um statt zu scrollen", async ({ page }) => {
    await page.setViewportSize({ width: 320, height: 640 });
    await showHome(page, "filled", [entry(1, "W".repeat(32))]);
    await expect(page.getByRole("link", { name: "W".repeat(32) })).toBeVisible();
    await noHorizontalScroll(page);
  });

  test("Laden: Statusmeldung „Lädt …“ je Abschnitt, die Links „Alle Termine“ und „Alle Teams“ bleiben", async ({ page }) => {
    await showHome(page, "loading", FIVE, "loading");
    await expect(page.getByRole("status").filter({ hasText: text.loading })).toHaveCount(2);
    await expect(page.getByRole("link", { name: text.all })).toBeVisible();
    await expect(page.getByRole("link", { name: text.allAppointments })).toBeVisible();
  });

  test("Termine laden noch, die Teams stehen schon da (und umgekehrt)", async ({ page }) => {
    await showHome(page, "filled", FIVE, "loading");
    await expect(page.getByRole("link", { name: "Technik" })).toBeVisible();
    await expect(page.getByRole("status").filter({ hasText: text.loading })).toHaveCount(1);

    await page.unroute(APPOINTMENTS);
    await page.unroute(LIST);
    await page.route(LIST, () => undefined);
    await page.route(APPOINTMENTS, (route) => json(route, { appointments: [appointmentEntry({ days: 1, title: "Probe" })], truncated: false }));
    await page.goto("/");
    await expect(page.getByRole("link", { name: /Probe/ })).toBeVisible();
    await expect(page.getByRole("status").filter({ hasText: text.loading })).toHaveCount(1);
  });

  test("Fehler: Hinweis und „Erneut versuchen“ lädt neu und setzt den Fokus auf die Abschnittsüberschrift", async ({ page }) => {
    await mockSession(page, { authenticated: true });
    let fail = true;
    await page.route(LIST, (route) => (fail ? json(route, { code: "internal", params: {} }, 500) : json(route, { teams: FIVE })));
    await page.goto("/");
    await expect(page.getByRole("alert")).toContainText(text.error);

    fail = false;
    await page.getByRole("button", { name: text.retry }).click();
    await expect(page.getByRole("link", { name: "Technik" })).toBeVisible();
    await expect(page.getByRole("heading", { level: 2, name: text.teams })).toBeFocused();
  });

  test("leer: Hinweis aus der Teamliste, „Erstes Team anlegen“ legt an und zeigt die Kachel", async ({ page }) => {
    await mockSession(page, { authenticated: true });
    let created = false;
    await page.route(LIST, (route) => json(route, { teams: created ? [entry(7, "Neu")] : [] }));
    await page.route(CREATE, (route) => {
      created = true;
      return json(route, { id: entry(7, "Neu").id, name: "Neu" });
    });
    await page.goto("/");
    await expect(page.getByText(text.empty)).toBeVisible();

    await page.getByRole("button", { name: text.createFirst }).click();
    const dialog = page.getByRole("dialog", { name: "Team anlegen" });
    await dialog.getByRole("textbox", { name: "Name" }).fill("Neu");
    await dialog.getByRole("button", { name: "Anlegen" }).click();
    await expect(page.getByRole("link", { name: "Neu" })).toBeVisible();
    await expect(page.getByText(text.empty)).toHaveCount(0);
    await expect(page.getByRole("heading", { level: 2, name: text.teams })).toBeFocused();
  });

  test("Kachel führt zur Teamliste, „Teams“ in der Navigation bleibt dasselbe Ziel", async ({ page }) => {
    await showHome(page, "filled");
    await page.getByRole("link", { name: "Technik" }).click();
    await expect(page).toHaveURL(/\/teams$/);
  });

  test("nächster Termin: Datumskachel, Titel, Zeit, Ort und Team; Klick öffnet das Detail", async ({ page }) => {
    const first = appointmentEntry({ days: 1, title: "Leiterrunde A1", location: "Gemeindehaus", team: "Leitungsteam" });
    await showHome(page, "filled", FIVE, [first, appointmentEntry({ days: 2, title: "Zweiter Termin" })]);
    const link = page.getByRole("link", { name: /Leiterrunde A1/ });
    const card = page.locator("article").filter({ has: link });
    await expect(link).toHaveCount(1);
    await expect(link).toHaveAttribute("href", `/termine/${first.id}`);
    await expect(link).toHaveText("Leiterrunde A1");
    await expect(card).toContainText("Gemeindehaus");
    await expect(card).toContainText("Leitungsteam");
    await expect(card).toContainText(/\d{2}:\d{2}/);
    await expect(card.locator("[aria-hidden='true']").first()).toBeVisible();
    await expect(page.getByText("Zweiter Termin")).toHaveCount(0);
    await expect(page.getByText(text.noAppointments)).toHaveCount(0);

    await page.route("**/api/v1/operations/appointment.get", (route) => json(route, first, 200));
    await link.click();
    await expect(page).toHaveURL(new RegExp(`/termine/${first.id}$`));
  });

  test("ein entfallender erster Termin wird übersprungen", async ({ page }) => {
    await showHome(page, "filled", FIVE, [
      appointmentEntry({ days: 1, title: "Abgesagt B1", status: "cancelled" }),
      appointmentEntry({ days: 2, title: "Stattfindend B2" }),
    ]);
    await expect(page.getByRole("link", { name: /Stattfindend B2/ })).toBeVisible();
    await expect(page.getByText("Abgesagt B1")).toHaveCount(0);
  });

  test("sind alle geladenen Termine entfallen, gilt der Leerzustand", async ({ page }) => {
    await showHome(page, "filled", FIVE, [appointmentEntry({ days: 1, title: "Abgesagt C1", status: "cancelled" })]);
    await expect(page.getByText(text.noAppointments)).toBeVisible();
    await expect(page.getByText("Abgesagt C1")).toHaveCount(0);
  });

  test("ein laufender Termin zählt als nächster", async ({ page }) => {
    await showHome(page, "filled", FIVE, [appointmentEntry({ days: -0.02, hours: 2, title: "Läuft D1" }), appointmentEntry({ days: 1, title: "Später D2" })]);
    await expect(page.getByRole("link", { name: /Läuft D1/ })).toBeVisible();
    await expect(page.getByText("Später D2")).toHaveCount(0);
  });

  test("ein Termin „Nur Zeitpunkt“ erscheint mit einer einzelnen Zeit", async ({ page }) => {
    await showHome(page, "filled", FIVE, [appointmentEntry({ days: 1, hours: 0, title: "Frist E1" })]);
    const card = page.locator("article").filter({ has: page.getByRole("link", { name: /Frist E1/ }) });
    await expect(card).toBeVisible();
    await expect(card).not.toContainText("–");
  });

  test("Link „Alle Termine“ führt nach /termine, „Alle Teams“ bleibt", async ({ page }) => {
    await showHome(page, "filled");
    await expect(page.getByRole("link", { name: text.all })).toHaveAttribute("href", "/teams");
    await page.getByRole("link", { name: text.allAppointments }).click();
    await expect(page).toHaveURL(/\/termine$/);
    await expect(page.getByRole("navigation").getByRole("link", { name: "Termine", exact: true }).first()).toHaveAttribute("aria-current", "page");
  });

  test("Fehler der Termine: „Erneut versuchen“ nur in „Als Nächstes“, die Teams bleiben sichtbar", async ({ page }) => {
    await mockSession(page, { authenticated: true });
    let fail = true;
    await page.route(LIST, (route) => json(route, { teams: FIVE }));
    await page.route(APPOINTMENTS, (route) =>
      fail ? json(route, { code: "internal", params: {} }, 500) : json(route, { appointments: [appointmentEntry({ days: 1, title: "Nachgeladen F1" })], truncated: false }),
    );
    await page.goto("/");
    await expect(page.getByRole("alert")).toHaveCount(1);
    await expect(page.getByRole("alert")).toContainText(text.nextError);
    await expect(page.getByRole("button", { name: text.retry })).toHaveCount(1);
    await expect(page.getByRole("link", { name: "Technik" })).toBeVisible();

    fail = false;
    await page.getByRole("button", { name: text.retry }).click();
    await expect(page.getByRole("link", { name: /Nachgeladen F1/ })).toBeVisible();
    await expect(page.getByRole("heading", { level: 2, name: text.next })).toBeFocused();
    await expect(page.getByRole("link", { name: "Technik" })).toBeVisible();
  });

  test("Fehler der Teams: „Erneut versuchen“ nur in „Meine Teams“, der nächste Termin bleibt sichtbar", async ({ page }) => {
    await showHome(page, "error", FIVE, [appointmentEntry({ days: 1, title: "Sichtbar G1" })]);
    await expect(page.getByRole("alert")).toHaveCount(1);
    await expect(page.getByRole("alert")).toContainText(text.error);
    await expect(page.getByRole("button", { name: text.retry })).toHaveCount(1);
    await expect(page.getByRole("link", { name: /Sichtbar G1/ })).toBeVisible();
  });

  for (const size of [
    { width: 320, height: 700 },
    { width: 768, height: 900 },
    { width: 1280, height: 800 },
  ]) {
    test(`auf der Startseite ist kein Menüpunkt aktiv, ${size.width} px`, async ({ page }) => {
      await page.setViewportSize(size);
      await showHome(page, "filled");
      await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
      await expect(page.locator("nav [aria-current]")).toHaveCount(0);
      await expect(page.getByRole("navigation").getByRole("link", { name: "Termine", exact: true }).first()).not.toHaveAttribute("aria-current");
    });
  }
});

const NEXT_STATES = ["filled", "empty", "loading", "error"] as const;

const SIZES = [
  { width: 320, height: 700 },
  { width: 768, height: 900 },
  { width: 1280, height: 800 },
] as const;

for (const locale of Object.keys(TEXTS) as Locale[]) {
  test.describe(`Startseite für Angemeldete, ${locale}`, () => {
    test.use({ locale });
    const text = TEXTS[locale];

    for (const state of ["loading", "empty", "error", "filled"] as State[]) {
      for (const scheme of ["light", "dark"] as const) {
        for (const size of SIZES) {
          test(`${state}, ${scheme}, ${size.width} px: axe ohne Verstöße, kein horizontales Scrollen`, async ({ page }) => {
            await page.setViewportSize(size);
            await page.emulateMedia({ colorScheme: scheme });
            await showHome(page, state);
            await expect(page.getByRole("heading", { level: 1, name: text.title })).toBeVisible();
            if (state === "filled") await expect(page.getByRole("link", { name: "Technik" })).toBeVisible();
            if (state === "empty") await expect(page.getByText(text.empty)).toBeVisible();
            if (state === "error") await expect(page.getByRole("alert")).toContainText(text.error);
            await expectNoA11yViolations(page);
            await noHorizontalScroll(page);
            // Belege für den PR: Ablage nur, wenn SCREENSHOT_DIR gesetzt ist.
            if (process.env.SCREENSHOT_DIR && locale === "de-DE") {
              await page.screenshot({ path: `${process.env.SCREENSHOT_DIR}/home-${state}-${scheme}-${size.width}.png`, fullPage: true });
            }
          });
        }
      }
    }
  });
}

for (const locale of Object.keys(TEXTS) as Locale[]) {
  test.describe(`Startseite, „Als Nächstes“, ${locale}`, () => {
    test.use({ locale });
    const text = TEXTS[locale];

    for (const state of NEXT_STATES) {
      for (const size of SIZES) {
        test(`${state}, ${size.width} px: axe ohne Verstöße, kein horizontales Scrollen, Tastatur erreicht den Link`, async ({ page }) => {
          await page.setViewportSize(size);
          const next: Next = state === "filled" ? [appointmentEntry({ days: 1, title: "Leiterrunde H1", location: "Gemeindehaus" })] : state === "empty" ? [] : state;
          await showHome(page, "filled", FIVE, next);
          await expect(page.getByRole("heading", { level: 1, name: text.title })).toBeVisible();
          await expect(page).toHaveTitle(text.documentTitle);
          if (state === "filled") await expect(page.getByRole("link", { name: /Leiterrunde H1/ })).toBeVisible();
          if (state === "empty") await expect(page.getByText(text.noAppointments)).toBeVisible();
          if (state === "error") await expect(page.getByRole("alert")).toContainText(text.nextError);
          await expectNoA11yViolations(page);
          await noHorizontalScroll(page);

          const all = page.getByRole("link", { name: text.allAppointments });
          await all.focus();
          await expect(all).toBeFocused();
          await page.keyboard.press("Enter");
          await expect(page).toHaveURL(/\/termine$/);
        });
      }
    }
  });
}
