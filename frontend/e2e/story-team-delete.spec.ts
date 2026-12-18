import { expect, test } from "@playwright/test";
import { createAppointmentViaApi, inDays } from "./support/appointments";
import { queryRows } from "./support/db";
import { createTeamViaApi, uniqueName } from "./support/teams";

// Story #12 „Team löschen“, mit den Terminen der Teams (#197, #336): Jedes Akzeptanzkriterium hat hier einen Test.
// Der Ablauf läuft gegen den echten Server, die Datenbank wird abgefragt.

const PREVIEW = "**/api/v1/operations/team.delete_preview";
const DELETE = "**/api/v1/operations/team.delete";

test.describe("Story #12: Team löschen", () => {
  test("Kriterien 1 bis 3: Bestätigung mit Zahl, Löschen samt Unter-Teams (wiederherstellbar), Verlaufseintrag je Team", async ({ page, request, baseURL }) => {
    const names = [uniqueName(), `B${uniqueName(11)}`, `C${uniqueName(11)}`];
    const bystander = uniqueName();
    const root = await createTeamViaApi(request, baseURL!, names[0]!);
    const child = await createTeamViaApi(request, baseURL!, names[1]!, root.id);
    const grandchild = await createTeamViaApi(request, baseURL!, names[2]!, child.id);
    const other = await createTeamViaApi(request, baseURL!, bystander);
    const ids = [root.id, child.id, grandchild.id];
    const deletedAt = (team: string) => queryRows("SELECT deleted_at IS NOT NULL FROM team WHERE id = :'team'", { team })[0]![0];
    await page.goto("/teams");

    await test.step("Kriterium 1: Die ausdrückliche Bestätigung nennt die Anzahl der betroffenen Objekte; Abbrechen löscht nichts", async () => {
      await page.getByRole("button", { name: `Team „${names[0]}“ löschen` }).click();
      const dialog = page.getByRole("dialog", { name: `Team „${names[0]}“ löschen?` });
      await expect(dialog).toContainText(`Das Team „${names[0]}“ und seine 2 Unter-Teams werden gelöscht.`);
      await expect(dialog.getByRole("definition")).toHaveText("2");
      await expect(dialog.getByRole("button", { name: "Team und 2 Unter-Teams löschen" })).toBeEnabled();

      await dialog.getByRole("button", { name: "Abbrechen" }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);
      expect(ids.map(deletedAt)).toEqual(["f", "f", "f"]);
      expect(queryRows("SELECT count(*) FROM history WHERE action = 'team.delete' AND object_id = ANY(:'ids'::uuid[])", { ids: `{${ids.join(",")}}` })).toEqual([["0"]]);
    });

    await test.step("Kriterium 2: Team und Unter-Teams sind weg, bleiben aber als gelöscht gekennzeichnet in der Datenbank (30 Tage wiederherstellbar)", async () => {
      await page.getByRole("button", { name: `Team „${names[0]}“ löschen` }).click();
      await page.getByRole("dialog").getByRole("button", { name: "Team und 2 Unter-Teams löschen" }).click();

      await expect(page.getByRole("dialog")).toHaveCount(0);
      await expect(page.getByRole("status").filter({ hasText: "Team gelöscht" })).toBeVisible();
      await page.reload();
      await expect(page.getByRole("button", { name: `Team ${bystander} umbenennen` })).toBeVisible();
      for (const name of names) await expect(page.getByText(name)).toHaveCount(0);

      expect(ids.map(deletedAt)).toEqual(["t", "t", "t"]);
      expect(deletedAt(other.id)).toBe("f");
      const groups = queryRows("SELECT DISTINCT deletion_group_id FROM team WHERE id = ANY(:'ids'::uuid[])", { ids: `{${ids.join(",")}}` });
      expect(groups).toHaveLength(1);
      expect(groups[0]![0]).not.toBe("");
    });

    await test.step("Kriterium 3: Das Löschen steht je Team mit Akteur und Zeitpunkt im Änderungsverlauf", async () => {
      const [[member = ""] = []] = queryRows("SELECT person_id FROM membership WHERE team_id = :'team'", { team: root.id });
      expect(member).not.toBe("");
      const history = queryRows(
        "SELECT object_id, action, object_kind, actor, occurred_at > now() - interval '10 minutes' AND occurred_at <= now() " +
          "FROM history WHERE action = 'team.delete' AND object_id = ANY(:'ids'::uuid[]) ORDER BY object_id",
        { ids: `{${ids.join(",")}}` },
      );
      expect(history).toEqual([...ids].sort().map((id) => [id, "team.delete", "team", member, "t"]));
      const correlation = queryRows("SELECT count(DISTINCT correlation_id) FROM history WHERE action = 'team.delete' AND object_id = ANY(:'ids'::uuid[])", { ids: `{${ids.join(",")}}` });
      expect(correlation).toEqual([["1"]]);
    });
  });

  test("Kriterium 4: Lade-, Fehler- und Berechtigungszustand des Dialogs sind gestaltet und auf 320 px bedienbar", async ({ page, request, baseURL }) => {
    await page.setViewportSize({ width: 320, height: 640 });
    const name = uniqueName();
    const team = await createTeamViaApi(request, baseURL!, name);
    let release!: () => void;
    const gate = new Promise<void>((resolve) => (release = resolve));
    let previews = 0;
    await page.route(PREVIEW, async (route) => {
      // Erste Zählung: erst Ladezustand, dann Fehler; „Erneut versuchen“ erreicht den echten Server.
      if (++previews > 1) return route.fallback();
      await gate;
      return route.fulfill({ status: 500, contentType: "application/json", body: JSON.stringify({ code: "internal", params: {} }) });
    });
    await page.route(DELETE, (route) => route.fulfill({ status: 500, contentType: "application/json", body: JSON.stringify({ code: "internal", params: {} }) }));
    await page.goto("/teams");
    const noHorizontalScroll = async () => expect(await page.evaluate(() => document.documentElement.scrollWidth <= document.documentElement.clientWidth)).toBe(true);

    await page.getByRole("button", { name: `Team „${name}“ löschen` }).click();
    const dialog = page.getByRole("dialog", { name: `Team „${name}“ löschen?` });
    await expect(dialog.getByRole("status")).toHaveText("Betroffene Teams und Termine werden gezählt …");
    await noHorizontalScroll();
    release();

    await expect(dialog.getByRole("alert")).toHaveText("Die betroffenen Teams und Termine konnten nicht gezählt werden.");
    await expect(dialog.getByRole("button", { name: "Erneut versuchen" })).toBeVisible();
    await noHorizontalScroll();
    await dialog.getByRole("button", { name: "Erneut versuchen" }).click();

    await dialog.getByRole("button", { name: "Team löschen", exact: true }).click();
    await expect(dialog.getByRole("alert")).toHaveText("Das Team konnte nicht gelöscht werden. Bitte erneut versuchen.");
    await noHorizontalScroll();
    await expect(dialog.getByRole("button", { name: "Abbrechen" })).toBeInViewport();
    expect(queryRows("SELECT deleted_at IS NULL FROM team WHERE id = :'team'", { team: team.id })).toEqual([["t"]]);

    await page.unroute(DELETE);
    await page.route(DELETE, (route) => route.fulfill({ status: 404, contentType: "application/json", body: JSON.stringify({ code: "not_found", params: {} }) }));
    await dialog.getByRole("button", { name: "Team löschen", exact: true }).click();
    await expect(dialog.getByRole("alert")).toContainText("Das Team gibt es nicht mehr, oder du bist nicht mehr Mitglied.");
    await expect(dialog.getByRole("button", { name: "Schließen" }).last()).toBeInViewport();
    await noHorizontalScroll();
  });

  test("Task #336: Dialog nennt Unter-Teams und Termine, danach sind Team und Termine weg und tragen deleted_at und die Gruppenkennung des Teams", async ({ page, request, baseURL }) => {
    const names = [uniqueName(), `B${uniqueName(11)}`];
    const root = await createTeamViaApi(request, baseURL!, names[0]!);
    const child = await createTeamViaApi(request, baseURL!, names[1]!, root.id);
    const bystander = await createTeamViaApi(request, baseURL!, uniqueName());
    const tag = uniqueName(8);
    const titles = [`${tag} Probe`, `${tag} Sitzung`, `${tag} Fest`];
    const appointment = (team: string, title: string, day: number) =>
      createAppointmentViaApi(request, baseURL!, { team_id: team, title, kind: "meeting", starts_local: inDays(day), ends_local: inDays(day, "20:00"), time_zone: "Europe/Berlin" });
    const [first, second, third] = await Promise.all([appointment(root.id, titles[0]!, 3), appointment(child.id, titles[1]!, 4), appointment(child.id, titles[2]!, 5)]);
    const kept = await appointment(bystander.id, `${tag} Bleibt`, 6);
    const ids = [first, second, third].map((created) => created.id);
    await page.goto("/teams");

    await page.getByRole("button", { name: `Team „${names[0]}“ löschen` }).click();
    const dialog = page.getByRole("dialog", { name: `Team „${names[0]}“ löschen?` });
    await expect(dialog).toContainText(`Das Team „${names[0]}“, sein Unter-Team und 3 Termine werden gelöscht.`);
    await expect(dialog.getByRole("term")).toHaveText(["Unter-Teams", "Termine"]);
    await expect(dialog.getByRole("definition")).toHaveText(["1", "3"]);
    await dialog.getByRole("button", { name: "Team, 1 Unter-Team und 3 Termine löschen", exact: true }).click();
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("status").filter({ hasText: "Team gelöscht" })).toBeVisible();

    await page.goto("/termine");
    await expect(page.getByText(`${tag} Bleibt`)).toBeVisible();
    for (const title of titles) await expect(page.getByText(title)).toHaveCount(0);
    await page.goto(`/termine/${first.id}`);
    await expect(page.getByRole("heading", { level: 1, name: "Termin nicht gefunden" })).toBeVisible();

    const group = (table: string, id: string) => queryRows(`SELECT deleted_at IS NOT NULL, deletion_group_id FROM ${table} WHERE id = :'id'`, { id })[0]!;
    const [, teamGroup = ""] = group("team", root.id);
    expect(teamGroup).not.toBe("");
    expect(group("team", child.id)[1]).toBe(teamGroup);
    for (const id of ids) expect(group("appointment", id)).toEqual(["t", teamGroup]);
    expect(group("appointment", kept.id)).toEqual(["f", ""]);
  });

  test("Task #336: Ein Team ohne Termine zeigt keine Zeile „Termine“", async ({ page, request, baseURL }) => {
    const name = uniqueName();
    await createTeamViaApi(request, baseURL!, name);
    await page.goto("/teams");

    await page.getByRole("button", { name: `Team „${name}“ löschen` }).click();
    const dialog = page.getByRole("dialog", { name: `Team „${name}“ löschen?` });

    await expect(dialog).toContainText(`Das Team „${name}“ hat keine Unter-Teams und wird gelöscht.`);
    await expect(dialog.getByRole("term")).toHaveCount(0);
    await expect(dialog.getByRole("button", { name: "Team löschen", exact: true })).toBeEnabled();
  });
});
