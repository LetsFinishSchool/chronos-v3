import { expect, test } from "@playwright/test";
import { queryRows } from "./support/db";
import { uniqueName } from "./support/teams";

// Story #9 „Team anlegen und umbenennen“: Jedes Akzeptanzkriterium hat hier einen Test; der Ablauf läuft gegen den echten Server,
// die Datenbank wird abgefragt.

test.describe("Story #9: Team anlegen und umbenennen", () => {
  test("anlegen macht zum Mitglied, umbenennen ändert den Namen, beides steht mit Akteur und Zeitpunkt im Verlauf", async ({ page }) => {
    const name = uniqueName();
    const renamed = uniqueName();
    let teamId = "";
    let member = "";
    await page.goto("/teams");
    await expect(page.getByRole("button", { name: "Team anlegen", exact: true })).toBeEnabled();

    await test.step("Kriterium 1: Ein Mitglied legt ein Team an und ist danach dessen Mitglied", async () => {
      await page.getByRole("button", { name: "Team anlegen", exact: true }).click();
      const createDialog = page.getByRole("dialog", { name: "Team anlegen" });
      await createDialog.getByRole("textbox", { name: "Name" }).fill(name);
      await createDialog.getByRole("button", { name: "Anlegen" }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);
      await expect(page.getByRole("listitem").filter({ hasText: name })).toBeVisible();

      [[teamId = ""] = []] = queryRows("SELECT id FROM team WHERE name = :'name'", { name });
      expect(teamId).not.toBe("");
      const members = queryRows(
        "SELECT m.person_id, p.kind FROM membership m JOIN person p ON p.id = m.person_id WHERE m.team_id = :'team'",
        { team: teamId },
      );
      expect(members).toHaveLength(1);
      expect(members[0]![1]).toBe("person");
      member = members[0]![0]!;
    });

    await test.step("Kriterium 2: Ein Team lässt sich umbenennen", async () => {
      await page.getByRole("button", { name: `Team ${name} umbenennen` }).click();
      const renameDialog = page.getByRole("dialog", { name: "Team umbenennen" });
      await expect(renameDialog.getByRole("textbox", { name: "Name" })).toHaveValue(name);
      await renameDialog.getByRole("textbox", { name: "Name" }).fill(renamed);
      await renameDialog.getByRole("button", { name: "Speichern" }).click();
      await expect(page.getByRole("status").filter({ hasText: "Team umbenannt" })).toBeVisible();
      await expect(page.getByRole("listitem").filter({ hasText: renamed })).toBeVisible();
      await expect(page.getByRole("listitem").filter({ hasText: name })).toHaveCount(0);

      await page.reload();
      await expect(page.getByRole("listitem").filter({ hasText: renamed })).toBeVisible();
      expect(queryRows("SELECT name FROM team WHERE id = :'team'", { team: teamId })).toEqual([[renamed]]);
    });

    await test.step("Kriterium 3: Anlegen und Umbenennen stehen mit Akteur und Zeitpunkt im Änderungsverlauf", async () => {
      const history = queryRows(
        "SELECT action, object_kind, actor, occurred_at > now() - interval '10 minutes' AND occurred_at <= now() " +
          "FROM history WHERE object_id = :'team' ORDER BY id",
        { team: teamId },
      );
      expect(history).toEqual([
        ["team.create", "team", member, "t"],
        ["team.rename", "team", member, "t"],
      ]);
    });
  });

  test("Kriterium 4: Leer-, Fehler- und Ladezustand sind gestaltet", async ({ page }) => {
    const list = "**/api/v1/operations/team.list";
    let release!: () => void;
    const gate = new Promise<void>((resolve) => (release = resolve));
    let calls = 0;
    await page.route(list, async (route) => {
      const call = ++calls;
      if (call === 1) await gate;
      if (call === 2) return route.fulfill({ status: 500, contentType: "application/json", body: JSON.stringify({ code: "internal", params: {} }) });
      return route.fulfill({ contentType: "application/json", body: JSON.stringify({ teams: [] }) });
    });
    await page.goto("/teams");

    await expect(page.getByRole("status").filter({ hasText: "Lädt …" })).toBeVisible();
    release();
    await expect(page.getByText("Du bist noch in keinem Team.")).toBeVisible();
    await expect(page.getByRole("button", { name: "Erstes Team anlegen" })).toBeVisible();

    await page.reload();
    await expect(page.getByRole("alert")).toContainText("Die Teams konnten nicht geladen werden.");
    await expect(page.getByRole("button", { name: "Erneut versuchen" })).toBeVisible();
  });
});
