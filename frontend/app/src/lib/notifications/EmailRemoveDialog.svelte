<script lang="ts">
  import { tick, untrack } from "svelte";
  import Alert from "#lib/components/Alert.svelte";
  import Button from "#lib/components/Button.svelte";
  import Dialog from "#lib/components/Dialog.svelte";
  import { t } from "#lib/i18n";
  import { clearEmail, type Targets } from "./api";

  type Props = {
    open?: boolean;
    /** Die Adresse, die entfernt werden soll; gilt beim Öffnen. */
    email: string;
    confirmed: boolean;
    onremoved: (targets: Targets) => void | Promise<void>;
  };

  let { open = $bindable(false), email, confirmed, onremoved }: Props = $props();

  const id = $props.id();
  const cancelId = `${id}-cancel`;
  let busy = $state(false);
  let failed = $state(false);

  $effect(() => {
    if (!open) return;
    untrack(() => {
      failed = false;
      void focusCancel();
    });
  });

  // Enter soll nichts Zerstörendes auslösen (Wireframe S312): Der Fokus liegt zuerst auf „Abbrechen“.
  async function focusCancel() {
    await tick();
    document.getElementById(cancelId)?.focus();
  }

  async function confirm() {
    if (busy) return;
    busy = true;
    failed = false;
    const result = await clearEmail();
    busy = false;
    if (result.kind === "cleared") {
      // Erst schließen: Der Dialog gibt den Fokus an den Auslöser zurück, und der Aufrufer setzt ihn danach neu.
      open = false;
      await onremoved(result.targets);
    } else {
      failed = true;
      void focusCancel();
    }
  }
</script>

<Dialog bind:open title={t("notify-email-remove-title")} {busy} stackedActions>
  <div class="content">
    <p class="address">{email}</p>
    <p>{t("notify-email-remove-text")}</p>
    {#if !confirmed}
      <p class="note">{t("notify-email-remove-pending")}</p>
    {/if}
    {#if failed}
      <Alert variant="danger">{t("notify-email-remove-error")}</Alert>
    {/if}
  </div>
  {#snippet primaryAction()}
    <Button variant="danger" loading={busy} onclick={confirm}>{busy ? t("button-loading") : t("notify-email-remove-confirm")}</Button>
  {/snippet}
  {#snippet secondaryAction()}
    <Button variant="secondary" id={cancelId} disabled={busy} onclick={() => (open = false)}>{t("button-cancel")}</Button>
  {/snippet}
</Dialog>

<style>
  .content {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .address {
    font-weight: var(--typography-body-m-semibold-font-weight);
  }

  .note {
    color: var(--text-secondary);
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
  }
</style>
