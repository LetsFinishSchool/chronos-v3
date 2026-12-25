<script lang="ts">
  import { tick, untrack } from "svelte";
  import Alert from "#lib/components/Alert.svelte";
  import Button from "#lib/components/Button.svelte";
  import Dialog from "#lib/components/Dialog.svelte";
  import { t } from "#lib/i18n";
  import { removeMember, type Member } from "#lib/teams/api";
  import { memberName } from "#lib/teams/members";

  type Props = {
    open?: boolean;
    teamId: string;
    /** Die Person, die entfernt werden soll; gilt beim Öffnen. */
    member: Member | undefined;
    /** Läuft nach dem Entfernen, bevor der Dialog sich schließt; der Dialog bleibt bis dahin im Ladezustand. */
    onremoved: (member: Member) => void | Promise<void>;
    /** Person oder Team gibt es nicht mehr: Die Seite lädt die Liste neu, der Dialog bleibt mit der Erklärung offen. */
    onstale: () => void;
    onclose?: () => void;
  };

  let { open = $bindable(false), teamId, member, onremoved, onstale, onclose }: Props = $props();

  // Der Dialog zeigt die Person so, wie sie beim Öffnen war; die Liste dahinter lädt eventuell schon ohne sie neu.
  let shown = $state<Member>();
  let busy = $state(false);
  let failed = $state(false);
  let gone = $state(false);
  let last = $state(false);
  let failedAlert = $state<HTMLElement>();
  // Schließt die Person den Dialog während des Entfernens, gehört die späte Antwort zu einem früheren Öffnen.
  let session = 0;

  $effect(() => {
    if (!open) return;
    untrack(() => {
      session += 1;
      shown = member;
      busy = false;
      failed = false;
      gone = false;
      last = false;
      // Der Fokus gehört nicht auf den Gefahr-Button: Enter soll das Entfernen nicht von selbst bestätigen.
      void tick().then(() => document.querySelector<HTMLElement>("[data-member-remove-keep]")?.focus());
    });
  });

  async function confirm() {
    if (busy || !shown) return;
    busy = true;
    failed = false;
    const mine = session;
    const target = shown;
    const result = await removeMember(teamId, target.personId);
    if (mine !== session) return;
    if (result.kind === "removed") {
      await onremoved(target);
      open = false;
      return;
    }
    busy = false;
    if (result.kind === "gone") {
      gone = true;
      onstale();
    } else if (result.kind === "last-member") {
      last = true;
    } else {
      failed = true;
    }
    await tick();
    if (gone || last) document.querySelector<HTMLElement>("[data-member-remove-close]")?.focus();
    else failedAlert?.focus();
  }

  const name = $derived(shown ? memberName(shown) : "");
</script>

<Dialog bind:open stackedActions title={t("team-member-remove-title", { name })} {busy} {onclose}>
  {#if gone}
    <Alert variant="warning">{t("team-member-remove-gone", { name })}</Alert>
  {:else}
    <div class="body">
      <p>{t(shown?.guest ? "team-member-remove-text-guest" : "team-member-remove-text", { name })}</p>
      {#if last}<Alert variant="warning">{t("team-member-remove-last")}</Alert>{/if}
      {#if failed}<Alert variant="danger" bind:ref={failedAlert}>{t("team-member-remove-error", { name })}</Alert>{/if}
    </div>
  {/if}
  {#snippet primaryAction()}
    {#if gone || last}
      <Button variant="secondary" data-member-remove-close onclick={() => (open = false)}>{t("dialog-close")}</Button>
    {:else}
      <Button variant="danger" loading={busy} onclick={confirm}>{busy ? t("button-loading") : t("team-members-remove")}</Button>
    {/if}
  {/snippet}
  {#snippet secondaryAction()}
    {#if !gone && !last}
      <Button variant="secondary" disabled={busy} data-member-remove-keep onclick={() => (open = false)}>{t("button-cancel")}</Button>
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
