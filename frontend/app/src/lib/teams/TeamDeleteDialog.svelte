<script lang="ts">
  import { RefreshCw } from "@lucide/svelte";
  import { tick, untrack } from "svelte";
  import Alert from "#lib/components/Alert.svelte";
  import Button from "#lib/components/Button.svelte";
  import Dialog from "#lib/components/Dialog.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import { t } from "#lib/i18n";
  import { deleteTeam, previewTeamDeletion, type Team } from "#lib/teams/api";

  type Props = {
    open?: boolean;
    /** Das Team, das gelöscht werden soll; gilt beim Öffnen. */
    team: Team | undefined;
    /** Läuft, bevor der Dialog sich schließt; der Dialog bleibt bis dahin im Lösch-Zustand. */
    ondeleted: () => void | Promise<void>;
    /** Der Server kennt das Team für diese Person nicht (mehr): Der Aufrufer lädt die Teams neu. */
    onunavailable?: () => void;
    onclose?: () => void;
  };

  let { open = $bindable(false), team, ondeleted, onunavailable, onclose }: Props = $props();

  type Phase =
    | { kind: "counting" }
    | { kind: "count-failed" }
    | { kind: "ready"; subTeams: number; appointments: number; deleteFailed: boolean }
    | { kind: "deleting"; subTeams: number; appointments: number }
    | { kind: "denied" };

  const id = $props.id();
  const cancelId = `${id}-cancel`;
  let phase = $state<Phase>({ kind: "counting" });
  // Antworten gehören zu dem Öffnen, das sie angefordert hat; Schließen und Neuzählen machen frühere ungültig.
  let session = 0;

  const ready = $derived(phase.kind === "ready" || phase.kind === "deleting" ? phase : undefined);

  $effect(() => {
    session += 1;
    if (!open) return;
    untrack(() => void count());
  });

  // Der Dialog öffnet sich in einem eigenen Effekt; erst danach ist „Abbrechen“ fokussierbar. Auch nach einem Zustandswechsel hat der Fokus sonst oft sein Element verloren.
  async function focusCancel() {
    await tick();
    document.getElementById(cancelId)?.focus();
  }

  // Mit beiden Zahlen stapeln die Aktionen anders; Svelte baut sie dann neu und der Fokus fällt auf den Seitenanfang zurück.
  async function refocusIfLost() {
    await tick();
    if (document.activeElement === document.body) document.getElementById(cancelId)?.focus();
  }

  async function count() {
    if (!team) return;
    const mine = ++session;
    phase = { kind: "counting" };
    void focusCancel();
    const result = await previewTeamDeletion(team.id);
    if (mine !== session) return;
    if (result.kind === "previewed") {
      const { subTeams, appointments } = result.preview;
      phase = { kind: "ready", subTeams, appointments, deleteFailed: false };
      void refocusIfLost();
    }
    else if (result.kind === "not-permitted") unavailable();
    else {
      phase = { kind: "count-failed" };
      void focusCancel();
    }
  }

  function unavailable() {
    phase = { kind: "denied" };
    void focusCancel();
    onunavailable?.();
  }

  async function confirm() {
    if (phase.kind !== "ready" || !team) return;
    const { subTeams, appointments } = phase;
    const mine = session;
    phase = { kind: "deleting", subTeams, appointments };
    const result = await deleteTeam(team.id);
    if (mine !== session) return;
    if (result.kind === "deleted") {
      await ondeleted();
      open = false;
    } else if (result.kind === "not-permitted") {
      unavailable();
    } else {
      phase = { kind: "ready", subTeams, appointments, deleteFailed: true };
      void focusCancel();
    }
  }
</script>

<Dialog bind:open title={t("team-delete-title", { name: team?.name ?? "" })} busy={phase.kind === "deleting"} stackedActions alwaysStacked={ready !== undefined && ready.subTeams > 0 && ready.appointments > 0} {onclose}>
  {#if phase.kind === "counting"}
    <p class="counting" role="status">{t("team-delete-counting")}</p>
    <div class="bars" aria-hidden="true"><span></span><span></span></div>
  {:else if phase.kind === "count-failed"}
    <Alert variant="danger">{t("team-delete-count-error")}</Alert>
    <div class="retry">
      <Button variant="secondary" onclick={count}>
        <span class="inline"><Icon icon={RefreshCw} />{t("team-delete-count-retry")}</span>
      </Button>
    </div>
  {:else if phase.kind === "denied"}
    <Alert variant="warning">{t("team-delete-denied")}</Alert>
  {:else if ready}
    <p class="text">{t("team-delete-text", { name: team?.name ?? "", children: ready.subTeams, appointments: ready.appointments })}</p>
    {#if ready.subTeams > 0}
      <dl class="count">
        <dt>{t("team-delete-children")}</dt>
        <dd>{ready.subTeams}</dd>
      </dl>
    {/if}
    {#if ready.appointments > 0}
      <dl class="count">
        <dt>{t("team-delete-appointments")}</dt>
        <dd>{ready.appointments}</dd>
      </dl>
    {/if}
    {#if phase.kind === "ready" && phase.deleteFailed}
      <div class="failed"><Alert variant="danger">{t("team-delete-error")}</Alert></div>
    {/if}
  {/if}
  {#snippet primaryAction()}
    {#if phase.kind !== "denied"}
      <Button variant="danger" disabled={phase.kind === "counting" || phase.kind === "count-failed"} loading={phase.kind === "deleting"} onclick={confirm}>
        {#if phase.kind === "deleting"}
          {t("button-loading")}
        {:else if phase.kind === "ready"}
          {t("team-delete-submit", { children: phase.subTeams, appointments: phase.appointments })}
        {:else}
          {t("team-delete-submit", { children: 0, appointments: 0 })}
        {/if}
      </Button>
    {/if}
  {/snippet}
  {#snippet secondaryAction()}
    <Button variant="secondary" id={cancelId} disabled={phase.kind === "deleting"} onclick={() => (open = false)}>
      {phase.kind === "denied" ? t("dialog-close") : t("button-cancel")}
    </Button>
  {/snippet}
</Dialog>

<style>
  p {
    margin: 0;
  }

  .counting {
    color: var(--text-muted);
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
  }

  .bars {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin-top: var(--space-3);
  }

  .bars span {
    height: var(--space-4);
    background: var(--bg-muted);
    border-radius: var(--radius-md);
  }

  .bars span:last-child {
    width: 60%;
  }

  .count {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    box-sizing: border-box;
    margin: var(--space-4) 0 0;
    padding: var(--space-3) var(--space-4);
    border: 1px solid var(--border-default);
    border-radius: var(--radius-md);
    color: var(--text-primary);
  }

  .count + .count {
    margin-top: var(--space-2);
  }

  .count dd {
    margin: 0;
    font-weight: var(--typography-body-m-semibold-font-weight);
  }

  .retry,
  .failed {
    margin-top: var(--space-4);
  }

  .inline {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
  }
</style>
