<script lang="ts">
  import { Plus } from "@lucide/svelte";
  import { t } from "#lib/i18n";
  import { createTeam } from "#lib/teams/api";
  import TeamNameDialog, { type SaveResult } from "#lib/teams/TeamNameDialog.svelte";

  type Props = {
    open?: boolean;
    oncreated: () => void;
    onclose?: () => void;
  };

  let { open = $bindable(false), oncreated, onclose }: Props = $props();

  async function save(name: string): Promise<SaveResult> {
    const result = await createTeam(name);
    return result.kind === "created" ? { kind: "saved" } : result;
  }
</script>

<TeamNameDialog
  bind:open
  title={t("team-create-title")}
  submitLabel={t("team-create-submit")}
  submitIcon={Plus}
  failedText={t("team-create-error")}
  {save}
  onsaved={oncreated}
  {onclose}
/>
