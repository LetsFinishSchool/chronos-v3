import { expect, test, type Page } from "@playwright/test";
import { insertAppointment, insertPerson, personOf } from "./support/appointments";
import { createFixture, openDetail, type Fixture } from "./support/appointment-detail";
import { json } from "./support/appointment-form";
import { expectNoA11yViolations } from "./support/axe";
import { input, insertDeleted, insertHistory, insertMessage, insertSystem, locked, MESSAGE_LIST, MESSAGE_POST, section, waitForLoaded } from "./support/messages";

const send = (page: Page) => section(page).getByRole("button", { name: "Senden" });
const posts = (page: Page): string[] => {
  const bodies: string[] = [];
  void page.route(MESSAGE_POST, async (route) => {
    bodies.push(route.request().postData() ?? "");
    await route.continue();
  });
  return bodies;
};

function mixed(fixture: Fixture) {
  const emma = insertPerson(`${fixture.prefix} Emma`, fixture.team.id);
  const own = personOf(fixture.team.id);
  insertMessage(fixture.id, emma, "Ich bringe Kuchen mit.\nKann jemand die Getränke übernehmen?", 50);
  insertSystem(fixture.id, own, { type: "updated", time: { starts_at: "2026-12-15T18:30:00Z", ends_at: "2026-12-15T20:00:00Z", previous_starts_at: "2026-12-14T18:00:00Z", previous_ends_at: "2026-12-14T20:00:00Z", time_zone: "Europe/Berlin" } }, 40);
  insertMessage(fixture.id, own, "Getränke übernehme ich.", 30);
  insertDeleted(fixture.id, emma, 20);
  insertSystem(fixture.id, own, { type: "updated", location: { location: "Pfarrsaal", previous_location: "Gemeindehaus" } }, 15);
  insertSystem(fixture.id, own, { type: "cancelled" }, 10);
  insertSystem(fixture.id, own, { type: "reinstated" }, 5);
  return emma;
}

test.describe("Nachrichten im Termin-Detail", () => {
  test("zeigt Nutzer-, gelöschte und Systemnachrichten aufsteigend, mit dem richtigen Text je Art", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      mixed(fixture);
      await openDetail(page, fixture);
      await waitForLoaded(page);
      const area = section(page);
      await expect(area.getByText(`${fixture.prefix} Emma`)).toBeVisible();
      await expect(area.getByText("Ich bringe Kuchen mit.")).toBeVisible();
      await expect(area.getByText("Du", { exact: true })).toBeVisible();
      await expect(area.getByText("Getränke übernehme ich.")).toBeVisible();
      await expect(area.getByText("Nachricht gelöscht")).toBeVisible();
      await expect(area.getByText(/^Termin verschoben: .*→.*\(Europe\/Berlin\)$/)).toBeVisible();
      await expect(area.getByText("Ort geändert: Gemeindehaus → Pfarrsaal")).toBeVisible();
      await expect(area.getByText("Termin entfällt")).toBeVisible();
      await expect(area.getByText("Termin findet wieder statt")).toBeVisible();

      const order = await area.locator("li").allInnerTexts();
      const at = (needle: RegExp) => order.findIndex((text) => needle.test(text));
      expect(at(/Kuchen/)).toBeLessThan(at(/Termin verschoben/));
      expect(at(/Termin verschoben/)).toBeLessThan(at(/Getränke übernehme ich/));
      expect(at(/Pfarrsaal/)).toBeLessThan(at(/Termin entfällt/));
      expect(at(/Termin entfällt/)).toBeLessThan(at(/wieder statt/));
      // Menü-Buttons folgen mit Löschen und Melden (#419, #420).
      await expect(area.getByRole("button", { name: /Weitere Aktionen/ })).toHaveCount(0);
    } finally {
      fixture.cleanup();
    }
  });

  test("lädt neueste 50 zuerst; „Ältere laden“ holt die nächste Seite und der Button verschwindet", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      insertHistory(fixture.id, personOf(fixture.team.id), 60);
      await openDetail(page, fixture);
      await waitForLoaded(page);
      const area = section(page);
      await expect(area.locator("li")).toHaveCount(50);
      await expect(area.getByText("Verlauf 60", { exact: true })).toBeVisible();
      await expect(area.getByText("Verlauf 11", { exact: true })).toBeVisible();
      await expect(area.getByText("Verlauf 10", { exact: true })).toHaveCount(0);

      const older = area.getByRole("button", { name: "Ältere laden" });
      const newest = area.getByText("Verlauf 11", { exact: true });
      await newest.scrollIntoViewIfNeeded();
      const before = (await newest.boundingBox())!.y;
      await older.click();
      await expect(area.locator("li")).toHaveCount(60);
      await expect(area.getByText("Verlauf 1", { exact: true })).toBeVisible();
      await expect(older).toHaveCount(0);
      // Der Lesepunkt bleibt stehen.
      expect(Math.abs((await newest.boundingBox())!.y - before)).toBeLessThan(2);
      await expect(area.getByRole("heading", { level: 2, name: "Nachrichten" })).toBeFocused();
      const order = await area.locator("li").allInnerTexts();
      expect(order[0]).toContain("Verlauf 1");
      expect(order[59]).toContain("Verlauf 60");
    } finally {
      fixture.cleanup();
    }
  });

  test("Ältere laden fehlgeschlagen: Meldung über der Liste, Liste bleibt, erneuter Versuch lädt", async ({ page, request }) => {
    const fixture = await createFixture(request);
    let fail = false;
    await page.route(MESSAGE_LIST, (route) => (fail && route.request().postData()?.includes("before") ? json(route, { code: "internal", params: {} }, 500) : route.continue()));
    try {
      insertHistory(fixture.id, personOf(fixture.team.id), 55);
      await openDetail(page, fixture);
      await waitForLoaded(page);
      const area = section(page);
      fail = true;
      await area.getByRole("button", { name: "Ältere laden" }).click();
      await expect(area.getByRole("alert")).toHaveText("Ältere Nachrichten konnten nicht geladen werden.");
      await expect(area.locator("li")).toHaveCount(50);
      fail = false;
      await area.getByRole("button", { name: "Ältere laden" }).click();
      await expect(area.locator("li")).toHaveCount(55);
      await expect(area.getByRole("alert")).toHaveCount(0);
    } finally {
      fixture.cleanup();
    }
  });

  test("Senden vor dem ersten Laden: der Verlauf lädt danach vollständig, „Ältere laden“ bleibt", async ({ page, request }) => {
    const fixture = await createFixture(request);
    let release: () => void = () => {};
    const gate = new Promise<void>((resolve) => (release = resolve));
    await page.route(MESSAGE_LIST, async (route) => {
      await gate;
      await route.continue();
    });
    try {
      insertHistory(fixture.id, personOf(fixture.team.id), 55);
      await openDetail(page, fixture);
      await input(page).fill("Zu früh");
      // Erst nach der Antwort des Servers freigeben: Sonst hängt es vom Zufall ab, ob die erste Seite die Nachricht schon enthält.
      const posted = page.waitForResponse((response) => response.url().endsWith("/message.post") && response.ok());
      await send(page).click();
      await posted;
      release();
      await expect(section(page).getByText("Zu früh", { exact: true })).toBeVisible();
      await expect(section(page).getByRole("button", { name: "Ältere laden" })).toBeVisible();
      await expect(section(page).locator("li")).toHaveCount(50);
    } finally {
      release();
      fixture.cleanup();
    }
  });

  test("Nach „Ältere laden“ liegt der Fokus wieder auf dem Button, solange es ältere Seiten gibt", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      insertHistory(fixture.id, personOf(fixture.team.id), 120);
      await openDetail(page, fixture);
      await waitForLoaded(page);
      const older = section(page).getByRole("button", { name: "Ältere laden" });
      await older.focus();
      await page.keyboard.press("Enter");
      await expect(section(page).locator("li")).toHaveCount(100);
      await expect(older).toBeFocused();
    } finally {
      fixture.cleanup();
    }
  });

  test("Wechsel zur Sperre nach Ablehnung durch den Server: der Hinweis bekommt den Fokus", async ({ page, request }) => {
    const fixture = await createFixture(request);
    await page.route(MESSAGE_POST, (route) => json(route, { code: "validation_error", params: { field: "appointment", reason: "ended" } }, 422));
    try {
      await openDetail(page, fixture);
      await waitForLoaded(page);
      await input(page).fill("Zu spät");
      await send(page).click();
      await expect(locked(page).locator("xpath=..")).toBeFocused();
    } finally {
      fixture.cleanup();
    }
  });

  test("Schreiben: Nachricht erscheint als eigene im Verlauf, das Feld leert sich und behält den Fokus", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      await openDetail(page, fixture);
      await waitForLoaded(page);
      const area = section(page);
      await expect(area.getByText("Noch keine Nachrichten")).toBeVisible();
      await input(page).fill("Ich komme etwas später.\nBis gleich!");
      await expect(area.getByText("35 / 2000")).toBeVisible();
      await send(page).click();
      await expect(area.getByText("Ich komme etwas später.")).toBeVisible();
      await expect(area.getByText("Du", { exact: true })).toBeVisible();
      await expect(area.getByText("Noch keine Nachrichten")).toHaveCount(0);
      await expect(input(page)).toHaveValue("");
      await expect(input(page)).toBeFocused();
      await expect(area.getByRole("status").filter({ hasText: "Nachricht gesendet" })).toBeAttached();

      await page.reload();
      await waitForLoaded(page);
      await expect(area.getByText("Ich komme etwas später.")).toBeVisible();
    } finally {
      fixture.cleanup();
    }
  });

  test("Leere Eingabe: Meldung am Feld erst beim Absenden, Fokus im Feld, nichts wird gesendet", async ({ page, request }) => {
    const fixture = await createFixture(request);
    const bodies = posts(page);
    try {
      await openDetail(page, fixture);
      await waitForLoaded(page);
      await expect(section(page).getByText("Bitte eine Nachricht eingeben.")).toHaveCount(0);
      await expect(send(page)).toBeEnabled();
      await input(page).fill("   \n ");
      await send(page).click();
      await expect(section(page).getByText("Bitte eine Nachricht eingeben.")).toBeVisible();
      await expect(input(page)).toBeFocused();
      await expect(input(page)).toHaveAttribute("aria-invalid", "true");
      expect(bodies).toHaveLength(0);
      await input(page).fill("Jetzt mit Text");
      await expect(section(page).getByText("Bitte eine Nachricht eingeben.")).toHaveCount(0);
    } finally {
      fixture.cleanup();
    }
  });

  test("Zu lange Eingabe: Meldung am Feld, Text bleibt vollständig, nichts wird gesendet", async ({ page, request }) => {
    const fixture = await createFixture(request);
    const bodies = posts(page);
    try {
      await openDetail(page, fixture);
      await waitForLoaded(page);
      const text = "ä".repeat(2037);
      await input(page).fill(text);
      await expect(section(page).getByText("2037 / 2000")).toBeVisible();
      await send(page).click();
      await expect(section(page).getByText("Die Nachricht darf höchstens 2.000 Zeichen lang sein.")).toBeVisible();
      await expect(input(page)).toBeFocused();
      await expect(input(page)).toHaveValue(text);
      expect(bodies).toHaveLength(0);
    } finally {
      fixture.cleanup();
    }
  });

  test("Fehler des Servers am Feld (body): Meldung, Text bleibt erhalten", async ({ page, request }) => {
    const fixture = await createFixture(request);
    await page.route(MESSAGE_POST, (route) => json(route, { code: "validation_error", params: { field: "body", reason: "too_long", max: "2000" } }, 422));
    try {
      await openDetail(page, fixture);
      await waitForLoaded(page);
      await input(page).fill("Text bleibt");
      await send(page).click();
      await expect(section(page).getByText("Die Nachricht darf höchstens 2.000 Zeichen lang sein.")).toBeVisible();
      await expect(input(page)).toHaveValue("Text bleibt");
    } finally {
      fixture.cleanup();
    }
  });

  test("Senden läuft: Button zeigt „Lädt …“ (aria-busy), Feld deaktiviert, zweites Absenden ausgeschlossen", async ({ page, request }) => {
    const fixture = await createFixture(request);
    let release: () => void = () => {};
    const gate = new Promise<void>((resolve) => (release = resolve));
    let calls = 0;
    await page.route(MESSAGE_POST, async (route) => {
      calls += 1;
      await gate;
      await route.continue();
    });
    try {
      await openDetail(page, fixture);
      await waitForLoaded(page);
      await input(page).fill("Eins");
      await send(page).click();
      const busy = section(page).getByRole("button", { name: "Lädt …" });
      await expect(busy).toBeDisabled();
      await expect(busy).toHaveAttribute("aria-busy", "true");
      await expect(input(page)).toBeDisabled();
      release();
      await expect(section(page).getByText("Eins", { exact: true })).toBeVisible();
      expect(calls).toBe(1);
    } finally {
      release();
      fixture.cleanup();
    }
  });

  test("Senden fehlgeschlagen: Meldung über dem Feld, Text bleibt, erneutes Senden gelingt", async ({ page, request }) => {
    const fixture = await createFixture(request);
    let fail = true;
    await page.route(MESSAGE_POST, (route) => (fail ? json(route, { code: "internal", params: {} }, 500) : route.continue()));
    try {
      await openDetail(page, fixture);
      await waitForLoaded(page);
      await input(page).fill("Noch einmal");
      await send(page).click();
      await expect(section(page).getByRole("alert")).toHaveText("Die Nachricht konnte nicht gesendet werden. Dein Text bleibt erhalten.");
      await expect(input(page)).toHaveValue("Noch einmal");
      await expect(input(page)).toBeEnabled();
      await expect(send(page)).toBeEnabled();
      fail = false;
      await send(page).click();
      await expect(section(page).getByText("Noch einmal", { exact: true })).toBeVisible();
      await expect(section(page).getByRole("alert")).toHaveCount(0);
    } finally {
      fixture.cleanup();
    }
  });

  test("Entfallender Termin: Hinweis statt Eingabe, der Verlauf bleibt lesbar", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      insertMessage(fixture.id, personOf(fixture.team.id), "Noch lesbar");
      const response = await request.post("/api/v1/operations/appointment.cancel", { data: { id: fixture.id }, headers: { origin: "http://127.0.0.1:4318" } });
      expect(response.ok()).toBe(true);
      await openDetail(page, fixture);
      await waitForLoaded(page);
      await expect(locked(page)).toBeVisible();
      await expect(section(page).getByText("Noch lesbar")).toBeVisible();
      await expect(input(page)).toHaveCount(0);
      await expect(send(page)).toHaveCount(0);
    } finally {
      fixture.cleanup();
    }
  });

  test("Vergangener Termin: Hinweis statt Eingabe, der Verlauf bleibt lesbar", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      const past = insertAppointment(fixture.team.id, `${fixture.prefix} Vorbei`, "-2 days");
      insertMessage(past, personOf(fixture.team.id), "Damals geschrieben");
      await openDetail(page, { id: past, title: `${fixture.prefix} Vorbei` });
      await waitForLoaded(page);
      await expect(locked(page)).toBeVisible();
      await expect(section(page).getByText("Damals geschrieben")).toBeVisible();
      await expect(input(page)).toHaveCount(0);
    } finally {
      fixture.cleanup();
    }
  });

  test("Der Server lehnt wegen entfallen oder vorbei ab: Der Bereich wechselt zum Hinweis, der Text geht nicht verloren", async ({ page, request }) => {
    for (const reason of ["cancelled", "ended"]) {
      const fixture = await createFixture(request);
      await page.route(MESSAGE_POST, (route) => json(route, { code: "validation_error", params: { field: "appointment", reason } }, 422));
      try {
        await openDetail(page, fixture);
        await waitForLoaded(page);
        await input(page).fill("Zu spät");
        await send(page).click();
        await expect(locked(page)).toBeVisible();
        await expect(input(page)).toHaveCount(0);
      } finally {
        await page.unroute(MESSAGE_POST);
        fixture.cleanup();
      }
    }
  });

  test("Termin nicht mehr verfügbar beim Senden: die Seite zeigt „Termin nicht gefunden“", async ({ page, request }) => {
    const fixture = await createFixture(request);
    try {
      await openDetail(page, fixture);
      await waitForLoaded(page);
      await page.route(MESSAGE_POST, (route) => json(route, { code: "not_found", params: {} }, 404));
      await page.route("**/api/v1/operations/appointment.get", (route) => json(route, { code: "not_found", params: {} }, 404));
      await input(page).fill("Hallo");
      await send(page).click();
      await expect(page.getByRole("heading", { level: 1, name: "Termin nicht gefunden" })).toBeVisible();
      await expect(section(page)).toHaveCount(0);
    } finally {
      fixture.cleanup();
    }
  });

  test("Nur Zeitpunkt (Frist): kein Bereich Nachrichten", async ({ page, request }) => {
    const fixture = await createFixture(request, { kind: "deadline" });
    try {
      await openDetail(page, fixture);
      await expect(page.getByRole("heading", { level: 2, name: "Antworten" })).toHaveCount(0);
      await expect(section(page)).toHaveCount(0);
    } finally {
      fixture.cleanup();
    }
  });

  test("Laden: Titel und Eingabe stehen sofort, Skelett mit Hinweis, danach der Verlauf", async ({ page, request }) => {
    const fixture = await createFixture(request);
    let release: () => void = () => {};
    const gate = new Promise<void>((resolve) => (release = resolve));
    await page.route(MESSAGE_LIST, async (route) => {
      await gate;
      await route.continue();
    });
    try {
      insertMessage(fixture.id, personOf(fixture.team.id), "Da bin ich");
      await openDetail(page, fixture);
      await expect(section(page).getByRole("heading", { level: 2, name: "Nachrichten" })).toBeVisible();
      await expect(section(page).getByRole("status").filter({ hasText: "Lädt …" })).toBeVisible();
      await expect(input(page)).toBeVisible();
      release();
      await expect(section(page).getByText("Da bin ich")).toBeVisible();
      await expect(section(page).getByRole("status").filter({ hasText: "Lädt …" })).toHaveCount(0);
    } finally {
      release();
      fixture.cleanup();
    }
  });

  test("Fehler beim Laden: Meldung und „Erneut versuchen“ nur im Bereich, Eingabe bleibt", async ({ page, request }) => {
    const fixture = await createFixture(request);
    let fail = true;
    await page.route(MESSAGE_LIST, (route) => (fail ? json(route, { code: "internal", params: {} }, 500) : route.continue()));
    try {
      insertMessage(fixture.id, personOf(fixture.team.id), "Nach dem Fehler");
      await openDetail(page, fixture);
      const area = section(page);
      await expect(area.getByRole("alert")).toHaveText("Die Nachrichten konnten nicht geladen werden.");
      await expect(input(page)).toBeVisible();
      await expect(page.getByRole("button", { name: "Zusage" })).toBeVisible();
      fail = false;
      await area.getByRole("button", { name: "Erneut versuchen" }).click();
      await expect(area.getByText("Nach dem Fehler")).toBeVisible();
      await expect(area.getByRole("alert")).toHaveCount(0);
      await expect(area.getByRole("heading", { level: 2, name: "Nachrichten" })).toBeFocused();
    } finally {
      fixture.cleanup();
    }
  });

  test("Termin nicht mehr verfügbar beim Laden der Nachrichten: die Seite lädt den Termin neu und zeigt „Termin nicht gefunden“", async ({ page, request }) => {
    const fixture = await createFixture(request);
    let appointmentCalls = 0;
    await page.route(MESSAGE_LIST, (route) => json(route, { code: "not_found", params: {} }, 404));
    // Die erste Antwort ist der Termin, wie er war; erst das Neuladen nach `not_found` der Nachrichten findet ihn nicht mehr.
    await page.route("**/api/v1/operations/appointment.get", (route) => {
      appointmentCalls += 1;
      return appointmentCalls === 1 ? route.continue() : json(route, { code: "not_found", params: {} }, 404);
    });
    try {
      await page.goto(`/termine/${fixture.id}`);
      await expect(page.getByRole("heading", { level: 1, name: "Termin nicht gefunden" })).toBeVisible();
      await expect(section(page)).toHaveCount(0);
      expect(appointmentCalls).toBe(2);
    } finally {
      fixture.cleanup();
    }
  });

  test("Englisch: Texte in der Oberfläche und Systemnachrichten", async ({ browser, request }) => {
    const fixture = await createFixture(request);
    const context = await browser.newContext({ locale: "en-GB" });
    const page = await context.newPage();
    try {
      insertSystem(fixture.id, personOf(fixture.team.id), { type: "cancelled" });
      await openDetail(page, { id: fixture.id, title: fixture.title });
      const area = page.getByRole("region", { name: "Messages" });
      await expect(area.getByText("Appointment cancelled")).toBeVisible();
      await expect(area.getByRole("textbox", { name: "Message" })).toBeVisible();
      await expect(area.getByRole("button", { name: "Send" })).toBeVisible();
    } finally {
      await context.close();
      fixture.cleanup();
    }
  });
});

const WIDTHS = [
  { width: 320, height: 700 },
  { width: 768, height: 900 },
  { width: 1280, height: 900 },
];

test.describe("Nachrichten: Maße und Barrierefreiheit", () => {
  for (const viewport of WIDTHS) {
    test(`${viewport.width} px: kein seitliches Scrollen, Blasen im Bereich, Bedienelemente mindestens 44 px`, async ({ page, request }) => {
      const fixture = await createFixture(request);
      try {
        mixed(fixture);
        insertMessage(fixture.id, personOf(fixture.team.id), "Ein sehr langes Wort ".repeat(10) + "x".repeat(120), 2);
        await page.setViewportSize(viewport);
        await openDetail(page, fixture);
        await waitForLoaded(page);
        const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
        expect(overflow).toBeLessThanOrEqual(0);

        const area = (await section(page).boundingBox())!;
        for (const item of await section(page).locator("li").all()) {
          const box = (await item.boundingBox())!;
          expect(box.x).toBeGreaterThanOrEqual(area.x);
          expect(box.x + box.width).toBeLessThanOrEqual(area.x + area.width + 0.5);
        }
        const field = (await input(page).boundingBox())!;
        expect(field.x + field.width).toBeLessThanOrEqual(area.x + area.width);
        expect((await send(page).boundingBox())!.height).toBeGreaterThanOrEqual(44);
      } finally {
        fixture.cleanup();
      }
    });

    test(`${viewport.width} px: Bereich steht unter Angaben und Antwortübersicht`, async ({ page, request }) => {
      const fixture = await createFixture(request);
      try {
        await page.setViewportSize(viewport);
        await openDetail(page, fixture);
        await waitForLoaded(page);
        const summary = page.getByRole("heading", { level: 2, name: "Antworten" });
        await expect(summary).toBeVisible();
        expect((await section(page).boundingBox())!.y).toBeGreaterThan((await summary.boundingBox())!.y);
      } finally {
        fixture.cleanup();
      }
    });

    test(`${viewport.width} px: axe ohne Verstöße beim Laden, beim Senden und bei fehlgeschlagenem „Ältere laden“`, async ({ page, request }) => {
      const fixture = await createFixture(request);
      let release: () => void = () => {};
      const gate = new Promise<void>((resolve) => (release = resolve));
      let hold = true;
      let failOlder = false;
      await page.route(MESSAGE_LIST, async (route) => {
        if (route.request().postData()?.includes("before")) return failOlder ? json(route, { code: "internal", params: {} }, 500) : route.continue();
        if (hold) await gate;
        return route.continue();
      });
      let releasePost: () => void = () => {};
      const postGate = new Promise<void>((resolve) => (releasePost = resolve));
      await page.route(MESSAGE_POST, async (route) => {
        await postGate;
        await route.continue();
      });
      try {
        insertHistory(fixture.id, personOf(fixture.team.id), 55);
        await page.setViewportSize(viewport);
        await openDetail(page, fixture);
        await expect(section(page).getByRole("status").filter({ hasText: "Lädt …" })).toBeVisible();
        await expectNoA11yViolations(page);
        hold = false;
        release();
        await waitForLoaded(page);

        failOlder = true;
        await section(page).getByRole("button", { name: "Ältere laden" }).click();
        await expect(section(page).getByRole("alert")).toBeVisible();
        await expectNoA11yViolations(page);

        await input(page).fill("Läuft");
        await send(page).click();
        await expect(section(page).getByRole("button", { name: "Lädt …" })).toBeDisabled();
        await expectNoA11yViolations(page);
      } finally {
        release();
        releasePost();
        fixture.cleanup();
      }
    });

    test(`${viewport.width} px: axe ohne Verstöße in Normal, Leer, Sperre, Fehler beim Laden, Fehler am Feld, Fehler beim Senden`, async ({ page, request }) => {
      const filled = await createFixture(request);
      const empty = await createFixture(request);
      const cancelled = await createFixture(request);
      let failList = false;
      let failPost = false;
      await page.route(MESSAGE_LIST, (route) => (failList ? json(route, { code: "internal", params: {} }, 500) : route.continue()));
      await page.route(MESSAGE_POST, (route) => (failPost ? json(route, { code: "internal", params: {} }, 500) : route.continue()));
      try {
        mixed(filled);
        await request.post("/api/v1/operations/appointment.cancel", { data: { id: cancelled.id }, headers: { origin: "http://127.0.0.1:4318" } });
        await page.setViewportSize(viewport);

        await openDetail(page, filled);
        await waitForLoaded(page);
        await expectNoA11yViolations(page);

        await openDetail(page, empty);
        await waitForLoaded(page);
        await expect(section(page).getByText("Noch keine Nachrichten")).toBeVisible();
        await expectNoA11yViolations(page);

        await send(page).click();
        await expect(section(page).getByText("Bitte eine Nachricht eingeben.")).toBeVisible();
        await expectNoA11yViolations(page);

        await input(page).fill("Text");
        failPost = true;
        await send(page).click();
        await expect(section(page).getByRole("alert")).toBeVisible();
        await expectNoA11yViolations(page);

        await openDetail(page, cancelled);
        await waitForLoaded(page);
        await expect(locked(page)).toBeVisible();
        await expectNoA11yViolations(page);

        failList = true;
        await openDetail(page, empty);
        await expect(section(page).getByRole("alert")).toBeVisible();
        await expectNoA11yViolations(page);
      } finally {
        filled.cleanup();
        empty.cleanup();
        cancelled.cleanup();
      }
    });
  }
});
