<script lang="ts">
  import { Plus } from "@lucide/svelte";
  import { t } from "#lib/i18n";
  import { createTeam, type Team } from "#lib/teams/api";
  import TeamNameDialog, { type SaveResult } from "#lib/teams/TeamNameDialog.svelte";

  type Props = {
    open?: boolean;
    /** Das übergeordnete Team; gilt beim Öffnen und nennt den Titel. */
    parent: Team | undefined;
    /** Das Team ist angelegt; der Dialog bleibt im Ladezustand, bis das Promise erfüllt ist. */
    oncreated: (team: Team, parent: Team) => void | Promise<void>;
    /** Der Server kennt das Oberteam für diese Person nicht mehr. */
    onunavailable: () => void | Promise<void>;
    onclose?: () => void;
  };

  let { open = $bindable(false), parent, oncreated, onunavailable, onclose }: Props = $props();

  async function save(name: string): Promise<SaveResult> {
    // Der Dialog ist nur mit Oberteam geöffnet; ohne gibt es nichts anzulegen.
    if (!parent) return { kind: "failed" };
    const result = await createTeam(name, parent.id);
    if (result.kind === "created") {
      await oncreated(result.team, parent);
      return { kind: "saved" };
    }
    if (result.kind === "not-permitted") await onunavailable();
    return result;
  }
</script>

<TeamNameDialog
  bind:open
  title={t("team-child-create-title", { parent: parent?.name ?? "" })}
  submitLabel={t("team-create-submit")}
  submitIcon={Plus}
  failedText={t("team-child-create-error")}
  notPermittedText={t("team-child-create-not-permitted", { parent: parent?.name ?? "" })}
  {save}
  {onclose}
/>
