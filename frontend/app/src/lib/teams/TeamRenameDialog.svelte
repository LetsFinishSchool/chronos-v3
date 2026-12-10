<script lang="ts">
  import { Check } from "@lucide/svelte";
  import { t } from "#lib/i18n";
  import { renameTeam, type Team } from "#lib/teams/api";
  import TeamNameDialog, { type SaveResult } from "#lib/teams/TeamNameDialog.svelte";

  type Props = {
    open?: boolean;
    /** Das Team, dessen Name im Feld vorbelegt wird; gilt beim Öffnen. */
    team: Team | undefined;
    onrenamed: (team: Team) => void | Promise<void>;
    onclose?: () => void;
  };

  let { open = $bindable(false), team, onrenamed, onclose }: Props = $props();

  async function save(name: string): Promise<SaveResult> {
    // Der Dialog ist nur mit Team geöffnet; ohne Team gibt es nichts zu speichern.
    if (!team) return { kind: "failed" };
    const result = await renameTeam(team.id, name);
    if (result.kind === "renamed") {
      await onrenamed(result.team);
      return { kind: "saved" };
    }
    return result;
  }
</script>

<TeamNameDialog
  bind:open
  title={t("team-rename-title")}
  submitLabel={t("team-rename-submit")}
  submitIcon={Check}
  initialName={team?.name}
  failedText={t("team-rename-error")}
  notPermittedText={t("team-rename-not-permitted")}
  {save}
  {onclose}
/>
