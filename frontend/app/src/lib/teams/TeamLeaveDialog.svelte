<script lang="ts">
  import { tick, untrack } from "svelte";
  import Alert from "#lib/components/Alert.svelte";
  import Button from "#lib/components/Button.svelte";
  import Dialog from "#lib/components/Dialog.svelte";
  import { t } from "#lib/i18n";
  import { leaveTeam } from "#lib/teams/api";

  type Props = {
    open?: boolean;
    teamId: string;
    teamName: string;
    /** Läuft nach dem Verlassen; die Seite wechselt dann zur Teamliste und der Dialog bleibt bis dahin im Ladezustand. */
    onleft: () => void | Promise<void>;
    /** Die Seite dahinter ist veraltet (Team weg, Mitgliedschaft weg oder inzwischen letztes Mitglied) und lädt neu. */
    onstale: () => void;
    onclose?: () => void;
  };

  let { open = $bindable(false), teamId, teamName, onleft, onstale, onclose }: Props = $props();

  type Outcome = "failed" | "last" | "gone";

  let shownName = $state("");
  let busy = $state(false);
  let outcome = $state<Outcome>();
  let failedAlert = $state<HTMLElement>();
  // Schließt die Person den Dialog während des Verlassens, gehört die späte Antwort zu einem früheren Öffnen.
  let session = 0;

  $effect(() => {
    if (!open) return;
    untrack(() => {
      session += 1;
      shownName = teamName;
      busy = false;
      outcome = undefined;
      // Der Fokus gehört nicht auf den Gefahr-Button: Enter soll das Verlassen nicht von selbst bestätigen.
      void tick().then(() => document.querySelector<HTMLElement>("[data-team-leave-keep]")?.focus());
    });
  });

  async function confirm() {
    if (busy) return;
    busy = true;
    outcome = undefined;
    const mine = session;
    const result = await leaveTeam(teamId);
    if (mine !== session) return;
    if (result.kind === "left") {
      await onleft();
      return;
    }
    busy = false;
    outcome = result.kind === "failed" ? "failed" : result.kind === "last-member" ? "last" : "gone";
    if (outcome !== "failed") onstale();
    await tick();
    if (outcome === "failed") failedAlert?.focus();
    else document.querySelector<HTMLElement>("[data-team-leave-close]")?.focus();
  }
</script>

<Dialog bind:open stackedActions title={t("team-leave-title", { name: shownName })} {busy} {onclose}>
  <div class="body">
    <p>{t("team-leave-text")}</p>
    {#if outcome === "failed"}
      <Alert variant="danger" bind:ref={failedAlert}>{t("team-leave-error")}</Alert>
    {:else if outcome === "last"}
      <Alert variant="warning">{t("team-leave-last")}</Alert>
    {:else if outcome === "gone"}
      <Alert variant="warning">{t("team-leave-gone")}</Alert>
    {/if}
  </div>
  {#snippet primaryAction()}
    {#if outcome === "last" || outcome === "gone"}
      <Button variant="secondary" data-team-leave-close onclick={() => (open = false)}>{t("dialog-close")}</Button>
    {:else}
      <Button variant="danger" loading={busy} onclick={confirm}>{busy ? t("button-loading") : t("team-leave-submit")}</Button>
    {/if}
  {/snippet}
  {#snippet secondaryAction()}
    {#if outcome !== "last" && outcome !== "gone"}
      <Button variant="secondary" disabled={busy} data-team-leave-keep onclick={() => (open = false)}>{t("button-cancel")}</Button>
    {/if}
  {/snippet}
</Dialog>

<style>
  .body {
    display: grid;
    gap: var(--space-4);
  }

  p {
    margin: 0;
    color: var(--text-primary);
  }
</style>
