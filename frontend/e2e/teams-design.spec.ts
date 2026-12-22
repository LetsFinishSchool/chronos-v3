import { expect, test, type Page, type Route } from "@playwright/test";
import { mockSession } from "./support/auth";
import { expectNoA11yViolations } from "./support/axe";

const LIST = "**/api/v1/operations/team.list";
const TEAMS = [
  { id: "0190a1b2-0000-7000-8000-000000000042", name: "Technik", parent_team_id: null, member: true },
  { id: "0190a1b2-0000-7000-8000-000000000044", name: "Ton", parent_team_id: "0190a1b2-0000-7000-8000-000000000042", member: true },
  { id: "0190a1b2-0000-7000-8000-000000000043", name: "Jugendkreis", parent_team_id: null, member: false },
];
const WIDTHS = [320, 768, 1280];
const STATES = ["filled", "empty", "loading", "error"] as const;
type State = (typeof STATES)[number];

function json(route: Route, body: unknown, status = 200) {
  return route.fulfill({ status, contentType: "application/json", body: JSON.stringify(body) });
}

async function show(page: Page, state: State, width: number) {
  await mockSession(page, { authenticated: true });
  await page.setViewportSize({ width, height: 800 });
  await page.route(LIST, (route) => {
    if (state === "loading") return;
    if (state === "empty") return json(route, { teams: [] });
    if (state === "error") return json(route, { code: "internal", params: {} }, 500);
    return json(route, { teams: TEAMS });
  });
  await page.goto("/teams");
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
  if (state === "filled") await expect(page.getByRole("listitem").first()).toBeVisible();
  if (state === "empty") await expect(page.locator(".empty-art")).toBeVisible();
  if (state === "error") await expect(page.getByRole("alert")).toBeVisible();
  if (state === "loading") await expect(page.locator("p.visually-hidden[role=status]")).toHaveCount(1);
}

async function expectNoHorizontalScroll(page: Page) {
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  expect(overflow).toBeLessThanOrEqual(0);
}

for (const [scheme, locale] of [
  ["light", "de-DE"],
  ["dark", "de-DE"],
  ["light", "en-GB"],
  ["dark", "en-GB"],
] as const) {
  test.describe(`Teamliste im App-Rahmen (${scheme}, ${locale})`, () => {
    // Ohne Bewegung: axe und Maße lesen sonst Zwischenwerte der Übergänge und der Dialog-Animation.
    test.use({ colorScheme: scheme, locale, reducedMotion: "reduce" });

    for (const width of WIDTHS) {
      for (const state of STATES) {
        test(`${state} bei ${width} px: kein horizontales Scrollen, axe ohne Verstöße`, async ({ page }) => {
          await show(page, state, width);
          await expectNoHorizontalScroll(page);
          await expectNoA11yViolations(page);
        });
      }

      test(`Dialoge bei ${width} px: axe ohne Verstöße, kein horizontales Scrollen`, async ({ page }) => {
        await show(page, "filled", width);
        await page.locator("[data-rename-team]").first().click();
        await expect(page.getByRole("dialog")).toBeVisible();
        await expectNoHorizontalScroll(page);
        await expectNoA11yViolations(page);
        await page.keyboard.press("Escape");
        await expect(page.getByRole("dialog")).toHaveCount(0);
        await page.locator("main").getByRole("button").first().click();
        await expect(page.getByRole("dialog")).toBeVisible();
        await expectNoHorizontalScroll(page);
        await expectNoA11yViolations(page);
      });

      test(`Unter-Team- und Löschdialog bei ${width} px: axe ohne Verstöße, kein horizontales Scrollen`, async ({ page }) => {
        await page.route("**/api/v1/operations/team.delete_preview", (route) =>
          json(route, { id: TEAMS[0]!.id, name: "Technik", sub_teams: 1, appointments: 0 }),
        );
        await show(page, "filled", width);
        await page.getByRole("button", { name: /(Unter-Team|sub-team).*Technik/i }).click();
        await expect(page.getByRole("dialog")).toBeVisible();
        await expectNoHorizontalScroll(page);
        await expectNoA11yViolations(page);
        await page.keyboard.press("Escape");
        await expect(page.getByRole("dialog")).toHaveCount(0);
        await page.locator("[data-delete-team]").first().click();
        await expect(page.getByRole("dialog")).toBeVisible();
        await expect(page.getByRole("dialog").getByRole("button").last()).toBeVisible();
        await expectNoHorizontalScroll(page);
        await expectNoA11yViolations(page);
      });

      test(`Statusmeldung nach dem Umbenennen bei ${width} px: axe ohne Verstöße, kein horizontales Scrollen`, async ({ page }) => {
        await page.route("**/api/v1/operations/team.rename", (route) => json(route, { id: TEAMS[0]!.id, name: "Technik 2" }));
        await show(page, "filled", width);
        await page.locator("[data-rename-team]").first().click();
        await page.getByRole("dialog").getByRole("button").last().click();
        await expect(page.getByRole("dialog")).toHaveCount(0);
        await expect(page.locator(".notice")).toBeVisible();
        await expectNoHorizontalScroll(page);
        await expectNoA11yViolations(page);
      });
    }
  });
}

test.describe("Gestaltung nach dem Entwurf Lagerfeuer", () => {
  test.use({ reducedMotion: "reduce" });

  test("Zeilen tragen die Initiale als Symbol ohne Text und stehen in einer Karte", async ({ page }) => {
    await show(page, "filled", 1280);
    await expect(page.getByRole("listitem").first()).not.toContainText("TTechnik");
    const avatar = page.locator(".avatar").first();
    expect(await avatar.evaluate((el) => getComputedStyle(el, "::before").content)).toBe('"T"');
    expect(await avatar.evaluate((el) => el.textContent)).toBe("");
    const card = await page.locator("ul.tree").evaluate((el) => {
      const style = getComputedStyle(el);
      return { radius: style.borderTopLeftRadius, shadow: style.boxShadow };
    });
    expect(card.radius).toBe("20px");
    expect(card.shadow).not.toBe("none");
  });

  test("Aktionen sind runde Symbol-Knöpfe mit Namen und Mindestgröße", async ({ page }) => {
    await show(page, "filled", 1280);
    const rename = page.getByRole("button", { name: /Technik.*umbenennen/ });
    const box = await rename.boundingBox();
    expect(box!.width).toBeGreaterThanOrEqual(44);
    expect(box!.height).toBeGreaterThanOrEqual(44);
    expect(await rename.evaluate((el) => getComputedStyle(el).borderRadius)).not.toBe("0px");
  });

  test("Leerzustand zeigt das Symbol im Kreis", async ({ page }) => {
    await show(page, "empty", 768);
    await expect(page.getByRole("button", { name: "Erstes Team anlegen" })).toBeVisible();
    const art = await page.locator(".empty-art").boundingBox();
    expect(art!.width).toBe(72);
    expect(art!.height).toBe(72);
  });

  test("Ladezustand: Skelett ist für Hilfstechnik verborgen, die Statusmeldung nennt das Laden", async ({ page }) => {
    await show(page, "loading", 320);
    await expect(page.locator("p.visually-hidden[role=status]")).toHaveText("Lädt …");
    await expect(page.locator(".skeleton-list")).toHaveAttribute("aria-hidden", "true");
    await expect(page.locator(".skeleton-list li")).toHaveCount(3);
  });

  test("„Team anlegen“ ist unter 768 px nur ein Symbol und behält den Namen", async ({ page }) => {
    await show(page, "filled", 320);
    const button = page.getByRole("button", { name: "Team anlegen", exact: true });
    const box = await button.boundingBox();
    expect(box!.width).toBe(box!.height);
    await page.setViewportSize({ width: 1280, height: 800 });
    expect((await button.boundingBox())!.width).toBeGreaterThan(100);
  });

  test("Dialoge: Bottom Sheet unter 768 px, darüber mittig", async ({ page }) => {
    await show(page, "filled", 320);
    await page.getByRole("button", { name: "Team anlegen", exact: true }).click();
    const sheet = (await page.getByRole("dialog").boundingBox())!;
    expect(sheet.x).toBe(0);
    expect(sheet.width).toBe(320);
    expect(sheet.y + sheet.height).toBeCloseTo(800, 0);
    await page.keyboard.press("Escape");
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.getByRole("button", { name: "Team anlegen", exact: true }).click();
    const centred = (await page.getByRole("dialog").boundingBox())!;
    expect(centred.x).toBeGreaterThan(0);
    expect(centred.y + centred.height).toBeLessThan(800);
  });
});
