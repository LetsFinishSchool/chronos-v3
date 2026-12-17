import { expect, test, type Page, type Route } from "@playwright/test";
import { expectNoA11yViolations } from "./support/axe";

const APPOINTMENT_LIST = "**/api/v1/operations/appointment.list";
const APPOINTMENT_GET = "**/api/v1/operations/appointment.get";
const TEAM_LIST = "**/api/v1/operations/team.list";
const TEAMS = [{ id: "0190a1b2-0000-7000-8000-000000000042", name: "Technik", parent_team_id: null, member: true }];
const ZONE = "Europe/Berlin";

function json(route: Route, body: unknown, status = 200) {
  return route.fulfill({ status, contentType: "application/json", body: JSON.stringify(body) });
}

function local(at: Date): string {
  const parts = Object.fromEntries(
    new Intl.DateTimeFormat("en-CA", { timeZone: ZONE, year: "numeric", month: "2-digit", day: "2-digit", hour: "2-digit", minute: "2-digit", second: "2-digit", hourCycle: "h23" })
      .formatToParts(at)
      .map((part) => [part.type, part.value]),
  );
  return `${parts.year}-${parts.month}-${parts.day}T${parts.hour}:${parts.minute}:${parts.second}`;
}

let counter = 0;
/** Ein Termin relativ zu jetzt; `hours` Dauer, 0 für eine Frist. */
function appointment(over: { days: number; hours?: number; title?: string; location?: string; status?: "planned" | "cancelled"; description?: string }) {
  counter += 1;
  const start = new Date(Date.now() + over.days * 86_400_000);
  const end = over.hours === 0 ? null : new Date(start.getTime() + (over.hours ?? 2) * 3_600_000);
  return {
    id: `0190a1b2-0000-7000-8000-${String(counter).padStart(12, "0")}`,
    team_id: TEAMS[0]!.id,
    team_name: "Technik",
    title: over.title ?? `Termin ${counter}`,
    description: over.description ?? "",
    location: over.location ?? "",
    kind: end ? "meeting" : "deadline",
    status: over.status ?? "planned",
    starts_at: start.toISOString(),
    ends_at: end?.toISOString() ?? null,
    starts_local: local(start),
    ends_local: end ? local(end) : null,
    time_zone: ZONE,
  };
}

const UPCOMING = [
  appointment({ days: 0.1, title: "Leiterrunde Dezember", location: "Gemeindehaus St. Markus" }),
  appointment({ days: 1, title: "Anmeldeschluss Winterfahrt", hours: 0 }),
  appointment({ days: 2, title: "Winterfahrt", hours: 80, location: "Jugendherberge Hohenfels" }),
  appointment({ days: 9, title: "Kassenprüfung", status: "cancelled", location: "Büro" }),
  appointment({ days: 40, title: "Planungstreffen Zeltlager" }),
  appointment({ days: 400, title: "Ein Termin weit in der Zukunft, dessen Titel so lang ist, dass er in einer schmalen Spalte umbrechen muss" }),
];
const PAST = [appointment({ days: -3, title: "Gruppenstunde" }), appointment({ days: -9, title: "Elternabend", status: "cancelled" }), appointment({ days: -50, title: "Vorstandssitzung" })];

const LANGUAGES = [
  {
    locale: "de-DE",
    loading: "Lädt …",
    error: "Die Termine konnten nicht geladen werden.",
    detailError: "Der Termin konnte nicht geladen werden.",
    retry: "Erneut versuchen",
    pastLink: "Vergangene",
    title: "Termine",
  },
  {
    locale: "en-GB",
    loading: "Loading …",
    error: "The appointments could not be loaded.",
    detailError: "The appointment could not be loaded.",
    retry: "Try again",
    pastLink: "Past",
    title: "Appointments",
  },
] as const;

type ListState = "loading" | "filled" | "truncated" | "single" | "all-cancelled" | "empty-member" | "empty-no-team" | "error";
const LIST_STATES: ListState[] = ["loading", "filled", "truncated", "single", "all-cancelled", "empty-member", "empty-no-team", "error"];

async function showList(page: Page, state: ListState) {
  await page.route(TEAM_LIST, (route) => json(route, { teams: state === "empty-no-team" ? [] : TEAMS }));
  await page.route(APPOINTMENT_LIST, (route) => {
    switch (state) {
      case "loading":
        return;
      case "error":
        return json(route, { code: "internal", params: {} }, 500);
      case "filled":
        return json(route, { appointments: UPCOMING, truncated: false });
      case "truncated":
        return json(route, { appointments: UPCOMING, truncated: true });
      case "single":
        return json(route, { appointments: UPCOMING.slice(0, 1), truncated: false });
      case "all-cancelled":
        return json(route, { appointments: [{ ...UPCOMING[3]!, status: "cancelled" }], truncated: false });
      default:
        return json(route, { appointments: [], truncated: false });
    }
  });
  await page.goto("/termine");
}

type PastState = "filled" | "truncated" | "empty" | "loading" | "error";
const PAST_STATES: PastState[] = ["filled", "truncated", "empty", "loading", "error"];

async function showPast(page: Page, state: PastState) {
  await page.route(APPOINTMENT_LIST, (route) => {
    switch (state) {
      case "loading":
        return;
      case "error":
        return json(route, { code: "internal", params: {} }, 500);
      case "empty":
        return json(route, { appointments: [], truncated: false });
      default:
        return json(route, { appointments: PAST, truncated: state === "truncated" });
    }
  });
  await page.goto("/termine/vergangen");
}

type DetailState = "full" | "cancelled" | "deadline" | "minimal" | "loading" | "error" | "not-found";
const DETAIL_STATES: DetailState[] = ["full", "cancelled", "deadline", "minimal", "loading", "error", "not-found"];

async function showDetail(page: Page, state: DetailState) {
  const full = { ...appointment({ days: 3, title: "Leiterrunde Dezember", location: "Gemeindehaus St. Markus", description: "Rückblick auf die Waldweihnacht.\nBitte Kalender mitbringen." }) };
  const byState = {
    full,
    cancelled: { ...full, status: "cancelled" },
    deadline: appointment({ days: 3, title: "Anmeldeschluss Winterfahrt", hours: 0 }),
    minimal: { ...appointment({ days: 3, title: "Donaudampfschifffahrtsgesellschaftskapitänsversammlung" }), location: "" },
  } as const;
  await page.route(APPOINTMENT_GET, (route) => {
    switch (state) {
      case "loading":
        return;
      case "error":
        return json(route, { code: "internal", params: {} }, 500);
      case "not-found":
        return json(route, { code: "not_found", params: {} }, 404);
      default:
        return json(route, byState[state]);
    }
  });
  await page.goto(`/termine/${full.id}`);
}

async function noHorizontalScroll(page: Page) {
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  expect(overflow).toBeLessThanOrEqual(0);
}

const VIEWPORTS = [
  { width: 320, height: 700 },
  { width: 768, height: 900 },
  { width: 1280, height: 900 },
];

for (const language of LANGUAGES) {
  test.describe(`${language.locale}`, () => {
    test.use({ locale: language.locale });

    for (const state of LIST_STATES) {
      test(`Liste „${state}“ ohne Verstöße gegen WCAG 2.2 AA`, async ({ page }) => {
        await showList(page, state);
        switch (state) {
          case "loading":
            await expect(page.getByRole("status").filter({ hasText: language.loading })).toBeVisible();
            break;
          case "error":
            await expect(page.getByRole("alert")).toContainText(language.error);
            break;
          case "empty-no-team":
          case "empty-member":
            await expect(page.getByRole("heading", { level: 1, name: language.title })).toBeVisible();
            await expect(page.locator("main p").first()).toBeVisible();
            break;
          default:
            await expect(page.getByRole("heading", { level: 1, name: language.title })).toBeVisible();
            await expect(page.locator("main a[href^='/termine/']").first()).toBeVisible();
        }
        await expectNoA11yViolations(page);
      });
    }

    for (const state of PAST_STATES) {
      test(`Vergangene „${state}“ ohne Verstöße gegen WCAG 2.2 AA`, async ({ page }) => {
        await showPast(page, state);
        if (state === "loading") await expect(page.getByRole("status").filter({ hasText: language.loading })).toBeVisible();
        else if (state === "error") await expect(page.getByRole("alert")).toContainText(language.error);
        else await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
        if (state === "filled" || state === "truncated") await expect(page.locator("main a[href^='/termine/']").first()).toBeVisible();
        await expectNoA11yViolations(page);
      });
    }

    for (const state of DETAIL_STATES) {
      test(`Detail „${state}“ ohne Verstöße gegen WCAG 2.2 AA`, async ({ page }) => {
        await showDetail(page, state);
        if (state === "loading") await expect(page.getByRole("status").filter({ hasText: language.loading })).toBeVisible();
        else if (state === "error") await expect(page.getByRole("alert")).toContainText(language.detailError);
        else await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
        await expectNoA11yViolations(page);
      });
    }
  });
}

test.describe("Breite", () => {
  for (const viewport of VIEWPORTS) {
    test(`kein horizontales Scrollen und keine Verstöße bei ${viewport.width} px`, async ({ page }) => {
      await page.setViewportSize(viewport);
      await showList(page, "truncated");
      await expect(page.locator("main a[href^='/termine/']").first()).toBeVisible();
      await noHorizontalScroll(page);
      await expectNoA11yViolations(page);

      await page.unrouteAll();
      await showPast(page, "truncated");
      await expect(page.locator("main a[href^='/termine/']").first()).toBeVisible();
      await noHorizontalScroll(page);

      for (const state of ["full", "cancelled", "minimal"] as const) {
        await page.unrouteAll();
        await showDetail(page, state);
        await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
        await noHorizontalScroll(page);
      }
      await expectNoA11yViolations(page);
    });
  }
});

test.describe("Tastatur", () => {
  test("Termin mit Tab erreichen, mit Enter öffnen, über „Termine“ zurückkehren; „Vergangene“ per Tastatur", async ({ page }) => {
    await showList(page, "filled");
    await expect(page.locator("main a[href^='/termine/']").first()).toBeVisible();

    const link = page.getByRole("link", { name: "Vergangene", exact: true });
    await link.focus();
    await page.keyboard.press("Enter");
    await expect(page).toHaveURL(/\/termine\/vergangen$/);
    await expect(page.getByRole("heading", { level: 1, name: "Vergangene Termine" })).toBeFocused();

    // Der Rücklink steht vor der Überschrift.
    await page.keyboard.press("Shift+Tab");
    await expect(page.locator("main").getByRole("link", { name: "Termine", exact: true })).toBeFocused();
    await page.keyboard.press("Enter");
    await expect(page).toHaveURL(/\/termine$/);

    // Die Karte „Als Nächstes“ ist ein Link und mit Enter erreichbar.
    await page.route(APPOINTMENT_GET, (route) => json(route, UPCOMING[0]!));
    const card = page.locator("main a[href^='/termine/']").first();
    await card.focus();
    await expect(card).toBeFocused();
    await page.keyboard.press("Enter");
    await expect(page).toHaveURL(new RegExp(`/termine/${UPCOMING[0]!.id}$`));
    await expect(page.getByRole("heading", { level: 1, name: UPCOMING[0]!.title })).toBeFocused();
  });

  test("Gruppen sind Listen mit Überschrift, Zeilen sind Links", async ({ page }) => {
    await showList(page, "filled");
    await expect(page.getByRole("heading", { level: 3, name: "Nächste Woche" })).toBeVisible();
    const group = page.getByRole("region", { name: "Diese Woche" });
    await expect(group.getByRole("list")).toBeVisible();
    await expect(group.getByRole("listitem").first().getByRole("link")).toBeVisible();
  });
});
