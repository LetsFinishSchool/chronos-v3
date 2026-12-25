<script lang="ts">
  import { tick, untrack } from "svelte";
  import Alert from "#lib/components/Alert.svelte";
  import Button from "#lib/components/Button.svelte";
  import Dialog from "#lib/components/Dialog.svelte";
  import { t } from "#lib/i18n";
  import { disablePush } from "./push";

  type Props = {
    open?: boolean;
    /** Die Abo-ID dieses Geräts beim Server; gilt beim Öffnen. */
    subscriptionId: string;
    onremoved: () => void | Promise<void>;
  };

  let { open = $bindable(false), subscriptionId, onremoved }: Props = $props();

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
    const result = await disablePush(subscriptionId);
    busy = false;
    if (result === "removed") {
      // Erst schließen: Der Dialog gibt den Fokus an den Auslöser zurück, und der Aufrufer setzt ihn danach neu.
      open = false;
      await onremoved();
    } else {
      failed = true;
      void focusCancel();
    }
  }
</script>

<Dialog bind:open title={t("notify-push-remove-title")} {busy} stackedActions>
  <div class="content">
    <p>{t("notify-push-remove-text")}</p>
    {#if failed}
      <Alert variant="danger">{t("notify-push-remove-error")}</Alert>
    {/if}
  </div>
  {#snippet primaryAction()}
    <Button variant="danger" loading={busy} onclick={confirm}>{busy ? t("button-loading") : t("notify-push-remove-confirm")}</Button>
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
  }
</style>
