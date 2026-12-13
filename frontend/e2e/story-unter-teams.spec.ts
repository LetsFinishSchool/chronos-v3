import { expect, test } from "@playwright/test";
import { queryRows } from "./support/db";
import { treeOutline, uniqueName } from "./support/teams";

// Story #10 „Unter-Teams anlegen und Team-Baum anzeigen“: Die Kriterien, die das Frontend betreffen, laufen hier gegen den echten
// Server, die Datenbank wird abgefragt. Zyklen schließt der Datenbanktest aus #186 aus (Teams werden in F-001 nicht verschoben).
// Unter-Teams ohne Mitgliedschaft und ihre Kennzeichnung prüfen die Tests zum Team-Baum (`teams.spec.ts`) und `team.list` (#189):
// Der Test-Principal ist die einzige Person, ein fremdes Team gäbe es nur per direktem Schreiben in die Datenbank.

test.describe("Story #10: Unter-Teams anlegen und Team-Baum anzeigen", () => {
  test("Unter-Team in Team und in Unter-Team, der Baum zeigt alle samt Unter-Teams, das Anlegen steht mit Akteur im Verlauf", async ({ page }) => {
    // Der Server sortiert Geschwister nach Name; die Anfangsbuchstaben legen die erwartete Reihenfolge fest.
    const rootName = uniqueName();
    const childName = `B${uniqueName(11)}`;
    const grandchildName = `C${uniqueName(11)}`;
    const names = [rootName, childName, grandchildName];
    const ids: Record<string, string> = {};
    await page.goto("/teams");
    await expect(page.getByRole("button", { name: "Team anlegen", exact: true })).toBeEnabled();

    await test.step("Ein Team auf oberster Ebene anlegen", async () => {
      await page.getByRole("button", { name: "Team anlegen", exact: true }).click();
      const dialog = page.getByRole("dialog", { name: "Team anlegen" });
      await dialog.getByRole("textbox", { name: "Name" }).fill(rootName);
      await dialog.getByRole("button", { name: "Anlegen" }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);
      await expect(page.getByRole("button", { name: `Unter-Team von ${rootName} anlegen` })).toBeVisible();
    });

    await test.step("Kriterium 1a: In einem Team ein Unter-Team anlegen", async () => {
      await page.getByRole("button", { name: `Unter-Team von ${rootName} anlegen` }).click();
      const dialog = page.getByRole("dialog", { name: `Unter-Team von „${rootName}“ anlegen` });
      await dialog.getByRole("textbox", { name: "Name" }).fill(childName);
      await dialog.getByRole("button", { name: "Anlegen" }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);
      await expect(page.getByRole("status").filter({ hasText: `Unter-Team „${childName}“ von „${rootName}“ angelegt.` })).toBeVisible();
    });

    await test.step("Kriterium 1b: In einem Unter-Team ein weiteres Unter-Team anlegen (drei Ebenen)", async () => {
      await page.getByRole("button", { name: `Unter-Team von ${childName} anlegen` }).click();
      const dialog = page.getByRole("dialog", { name: `Unter-Team von „${childName}“ anlegen` });
      await dialog.getByRole("textbox", { name: "Name" }).fill(grandchildName);
      await dialog.getByRole("button", { name: "Anlegen" }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);
      await expect(page.getByRole("status").filter({ hasText: `Unter-Team „${grandchildName}“ von „${childName}“ angelegt.` })).toBeVisible();
    });

    await test.step("Kriterium 2: Der Baum zeigt alle Teams der Person samt Unter-Teams an ihrer Stelle", async () => {
      await page.reload();
      await expect(page.getByRole("button", { name: `Team ${grandchildName} umbenennen` })).toBeVisible();
      expect((await treeOutline(page)).filter((row) => names.includes(row.name))).toEqual([
        { depth: 0, name: rootName, notMember: false, canRename: true },
        { depth: 1, name: childName, notMember: false, canRename: true },
        { depth: 2, name: grandchildName, notMember: false, canRename: true },
      ]);

      for (const name of names) {
        const [[id = ""] = []] = queryRows("SELECT id FROM team WHERE name = :'name'", { name });
        expect(id).not.toBe("");
        ids[name] = id;
      }
      expect(queryRows("SELECT coalesce(parent_team_id::text, '-') FROM team WHERE id = :'team'", { team: ids[rootName]! })).toEqual([["-"]]);
      expect(queryRows("SELECT coalesce(parent_team_id::text, '-') FROM team WHERE id = :'team'", { team: ids[childName]! })).toEqual([[ids[rootName]!]]);
      expect(queryRows("SELECT coalesce(parent_team_id::text, '-') FROM team WHERE id = :'team'", { team: ids[grandchildName]! })).toEqual([[ids[childName]!]]);
    });

    await test.step("Kriterium 3: Das Anlegen steht mit Akteur und Zeitpunkt im Änderungsverlauf", async () => {
      const [[member = ""] = []] = queryRows("SELECT person_id FROM membership WHERE team_id = :'team'", { team: ids[rootName]! });
      expect(member).not.toBe("");
      for (const name of names) {
        const history = queryRows(
          "SELECT action, object_kind, actor, occurred_at > now() - interval '10 minutes' AND occurred_at <= now() " +
            "FROM history WHERE object_id = :'team' ORDER BY id",
          { team: ids[name]! },
        );
        expect(history, name).toEqual([["team.create", "team", member, "t"]]);
      }
    });
  });
});
