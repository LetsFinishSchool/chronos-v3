import { expect, test, type Locator, type Page } from "@playwright/test";
import { createAppointmentViaApi, deleteAppointments } from "./support/appointments";
import { fillWhen, openDialog } from "./support/appointment-form";
import { openEdit } from "./support/appointment-detail";
import { expectNoA11yViolations } from "./support/axe";
import { createTeamViaApi, uniqueName } from "./support/teams";

const baseURL = "http://127.0.0.1:4318";

// Der Termin liegt in Europe/Berlin; der Browser steht in der Zone der Person. Der 16.12.2030 ist ein Montag, der 15.7.2030 auch.
const WINTER = { starts_local: "2030-12-16T19:00:00", ends_local: "2030-12-16T21:00:00" };
const SUMMER = { starts_local: "2030-07-15T19:00:00", ends_local: "2030-07-15T21:00:00" };

type Fixture = { prefix: string; team: { id: string; name: string }; winter: string; summer: string };

async function createFixture(request: import("@playwright/test").APIRequestContext): Promise<Fixture> {
  const prefix = `Tz${uniqueName(6)}`;
  const team = await createTeamViaApi(request, baseURL, uniqueName());
  const make = (title: string, times: typeof WINTER) => createAppointmentViaApi(request, baseURL, { team_id: team.id, title: `${prefix}${title}`, kind: "meeting", ...times });
  return { prefix, team, winter: (await make("Winter", WINTER)).id, summer: (await make("Sommer", SUMMER)).id };
}

// Zeile oder Karte „Als Nächstes“: Zeit und Ort stehen neben dem Titel-Link, nicht darin.
const row = (page: Page, title: string): Locator => page.locator("main li, main article").filter({ has: page.locator("a[href^='/termine/']", { hasText: title }) });
const definition = (page: Page, index: number): Locator => page.getByRole("definition").nth(index);

/** Ein Browser, der keine Zone nennt. */
async function withoutBrowserZone(page: Page) {
  await page.addInitScript(() => {
    const original = Intl.DateTimeFormat.prototype.resolvedOptions;
    Intl.DateTimeFormat.prototype.resolvedOptions = function () {
      return { ...original.call(this), timeZone: undefined as unknown as string };
    };
  });
}

test.describe("Zeiten in der Zone der Person", () => {
  test.describe("Browser in Europe/Berlin (Zone gleich)", () => {
    test.use({ timezoneId: "Europe/Berlin" });

    test("Liste und Detail zeigen die Zeit ohne Zusatzangabe, im Sommer wie im Winter", async ({ page, request }) => {
      const fixture = await createFixture(request);
      try {
        await page.goto(`/termine/${fixture.summer}`);
        await expect(definition(page, 0)).toHaveText("Montag, 15. Juli 2030");
        await expect(definition(page, 1)).toHaveText("19:00 – 21:00 Uhr");

        await page.goto("/termine");
        await expect(row(page, fixture.prefix)).toHaveCount(2);
        for (const title of ["Sommer", "Winter"]) {
          await expect(row(page, `${fixture.prefix}${title}`)).toContainText("19:00 – 21:00 Uhr");
          await expect(row(page, `${fixture.prefix}${title}`)).not.toContainText("Europe/Berlin");
        }
        await expect(page.getByText("Die Zeitzone deines Geräts ist nicht bekannt.")).toHaveCount(0);

        const dialog = await openDialog(page);
        await fillWhen(dialog, "Beginn", "2030-12-16", "19:00");
        await expect(dialog.getByText("Alle Zeiten gelten in Europe/Berlin.")).toBeVisible();
        await expect(dialog.getByText(/^Bei dir:/)).toHaveCount(0);
      } finally {
        deleteAppointments(fixture.prefix);
      }
    });
  });

  test.describe("Browser in America/New_York (Zone weicht ab)", () => {
    test.use({ timezoneId: "America/New_York" });

    test("im Sommer und im Winter steht die Zeit der Person vorn und die des Termins dahinter, in Detail und Liste", async ({ page, request }) => {
      const fixture = await createFixture(request);
      try {
        for (const [id, day] of [
          [fixture.summer, "Montag, 15. Juli 2030"],
          [fixture.winter, "Montag, 16. Dezember 2030"],
        ] as const) {
          await page.goto(`/termine/${id}`);
          await expect(definition(page, 0)).toHaveText(day);
          await expect(definition(page, 1)).toContainText("13:00 – 15:00 Uhr");
          await expect(definition(page, 1)).toContainText("19:00 – 21:00 Uhr (Europe/Berlin)");
        }

        await page.goto("/termine");
        for (const title of ["Sommer", "Winter"]) {
          await expect(row(page, `${fixture.prefix}${title}`)).toContainText("13:00 – 15:00 Uhr");
          await expect(row(page, `${fixture.prefix}${title}`)).toContainText("19:00 – 21:00 Uhr (Europe/Berlin)");
        }
      } finally {
        deleteAppointments(fixture.prefix);
      }
    });
  });

  test.describe("Browser in Asia/Tokyo (Tagwechsel)", () => {
    test.use({ timezoneId: "Asia/Tokyo" });

    test("Tag, Kachel und Monatsgruppe folgen der Zone der Person, die Zusatzzeile nennt den Tag des Termins", async ({ page, request }) => {
      const fixture = await createFixture(request);
      // 19:00 in Berlin am 31.12. ist in Tokio schon der 1.1. des Folgejahres.
      const newYear = await createAppointmentViaApi(request, baseURL, {
        team_id: fixture.team.id,
        title: `${fixture.prefix}Silvester`,
        kind: "meeting",
        starts_local: "2030-12-31T19:00:00",
        ends_local: "2030-12-31T21:00:00",
      });
      try {
        await page.goto(`/termine/${fixture.winter}`);
        await expect(definition(page, 0)).toHaveText("Dienstag, 17. Dezember 2030");
        await expect(definition(page, 1)).toContainText("03:00 – 05:00 Uhr");
        await expect(definition(page, 1)).toContainText("Montag, 16. Dezember, 19:00 – 21:00 Uhr (Europe/Berlin)");

        await page.goto("/termine");
        const winter = row(page, `${fixture.prefix}Winter`);
        await expect(winter).toContainText("03:00 – 05:00 Uhr");
        await expect(winter).toContainText(/Mo\.?, 16\.12\., 19:00 – 21:00 Uhr \(Europe\/Berlin\)/);
        await expect(winter.locator(".tile")).toHaveText(/Di.*17.*Dez/);
        await expect(page.getByRole("heading", { name: "Januar 2031" }).locator("..").locator(`a[href="/termine/${newYear.id}"]`)).toBeVisible();
      } finally {
        deleteAppointments(fixture.prefix);
      }
    });
  });

  test.describe("Dialoge in Europe/London", () => {
    test.use({ timezoneId: "Europe/London" });

    test("Anlegen und Bearbeiten zeigen die Eingabe vorab in der Zone der Person, die Eingabe bleibt in der des Termins", async ({ page, request }) => {
      const fixture = await createFixture(request);
      try {
        const create = await openDialog(page);
        await fillWhen(create, "Beginn", "2030-12-16", "19:00");
        await fillWhen(create, "Ende", "2030-12-16", "21:00");
        await expect(create.getByText("Alle Zeiten gelten in Europe/Berlin.")).toBeVisible();
        await expect(create.getByText(/^Bei dir: .*18:00 – 20:00 Uhr \(Europe\/London\)$/)).toBeVisible();
        // Über Mitternacht der Person
        await fillWhen(create, "Beginn", "2030-12-16", "00:30");
        await fillWhen(create, "Ende", "2030-12-16", "02:00");
        await expect(create.getByText(/^Bei dir: .*23:30 Uhr – .*01:00 Uhr \(Europe\/London\)$/)).toBeVisible();
        await create.getByRole("button", { name: "Abbrechen" }).click();

        await page.goto(`/termine/${fixture.winter}`);
        const edit = await openEdit(page, `${fixture.prefix}Winter`);
        await expect(edit.getByRole("group", { name: "Beginn" }).getByLabel("Uhrzeit")).toHaveValue("19:00");
        await expect(edit.getByText(/^Bei dir: .*18:00 – 20:00 Uhr \(Europe\/London\)$/)).toBeVisible();
        await fillWhen(edit, "Beginn", "2030-12-16", "20:00");
        await expect(edit.getByText(/^Bei dir: .*19:00 – 20:00 Uhr \(Europe\/London\)$/)).toBeVisible();
      } finally {
        deleteAppointments(fixture.prefix);
      }
    });
  });

  test.describe("Browser ohne Zone", () => {
    test("Hinweis oben, jede Zeit nennt die Zone des Termins, im Dialog keine Umrechnung", async ({ page, request }) => {
      const fixture = await createFixture(request);
      await withoutBrowserZone(page);
      try {
        await page.goto("/termine");
        await expect(page.getByRole("status").filter({ hasText: "Die Zeitzone deines Geräts ist nicht bekannt." })).toBeVisible();
        await expect(row(page, `${fixture.prefix}Winter`)).toContainText("19:00 – 21:00 Uhr (Europe/Berlin)");

        await page.goto(`/termine/${fixture.winter}`);
        await expect(page.getByRole("status").filter({ hasText: "Alle Zeiten stehen in der Zeitzone der Termine." })).toBeVisible();
        await expect(definition(page, 0)).toHaveText("Montag, 16. Dezember 2030");
        await expect(definition(page, 1)).toHaveText("19:00 – 21:00 Uhr (Europe/Berlin)");

        const edit = await openEdit(page, `${fixture.prefix}Winter`);
        await expect(edit.getByText(/^Bei dir:/)).toHaveCount(0);
      } finally {
        deleteAppointments(fixture.prefix);
      }
    });
  });
});

const LANGUAGES = [
  { locale: "de-DE", unknown: "Die Zeitzone deines Geräts ist nicht bekannt." },
  { locale: "en-GB", unknown: "The time zone of your device is not known." },
] as const;
const ZONES = ["Europe/Berlin", "Europe/London", "Asia/Tokyo", "unbekannt"] as const;

for (const { locale, unknown } of LANGUAGES) {
  for (const zone of ZONES) {
    test.describe(`${locale}, Zone ${zone}`, () => {
      test.use({ locale, timezoneId: zone === "unbekannt" ? "Europe/Berlin" : zone });

      for (const width of [320, 1280]) {
        test(`Liste, Detail und Dialog ohne Verstöße gegen WCAG 2.2 AA, ohne horizontales Scrollen bei ${width} px`, async ({ page, request }) => {
          const fixture = await createFixture(request);
          if (zone === "unbekannt") await withoutBrowserZone(page);
          await page.setViewportSize({ width, height: 800 });
          const noOverflow = async () => expect(await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth)).toBeLessThanOrEqual(0);
          try {
            await page.goto("/termine");
            await expect(row(page, `${fixture.prefix}Winter`)).toBeVisible();
            if (zone === "unbekannt") await expect(page.getByText(unknown)).toBeVisible();
            await noOverflow();
            await expectNoA11yViolations(page);

            await page.goto(`/termine/${fixture.winter}`);
            await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
            await expect(page.getByRole("definition").nth(1)).toBeVisible();
            await noOverflow();
            await expectNoA11yViolations(page);

            await page.getByRole("button", { name: /bearbeiten|edit/i }).first().click();
            await expect(page.getByRole("dialog")).toBeVisible();
            await expect(page.getByRole("dialog").getByRole("textbox").first()).toBeVisible();
            await expectNoA11yViolations(page);
          } finally {
            deleteAppointments(fixture.prefix);
          }
        });
      }
    });
  }
}
