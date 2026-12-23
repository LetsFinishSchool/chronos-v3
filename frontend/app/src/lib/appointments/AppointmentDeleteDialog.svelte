<script lang="ts">
  import { Ban, Trash2 } from "@lucide/svelte";
  import { tick, untrack } from "svelte";
  import Alert from "#lib/components/Alert.svelte";
  import Button from "#lib/components/Button.svelte";
  import Dialog from "#lib/components/Dialog.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import { t } from "#lib/i18n";
  import { deleteAppointment } from "./api";

  type Props = {
    open?: boolean;
    id: string;
    /** Titel und Zeit des Termins, damit auch zwei Termine mit gleichem Titel unterscheidbar sind. */
    title: string;
    when: string;
    cancelled: boolean;
    /** Wird nach dem Löschen aufgerufen; die Seite wechselt dann zur Liste und der Dialog bleibt bis dahin im Ladezustand. */
    ondeleted: () => void | Promise<void>;
    /** Der Termin ist nicht mehr verfügbar: Die Seite dahinter ist veraltet. */
    onstale: () => void;
    /** „Stattdessen entfallen lassen“: Die Seite schließt diesen Dialog und öffnet den zum Entfallenlassen. */
    oninstead: () => void;
    onclose?: () => void;
  };

  let { open = $bindable(false), id, title, when, cancelled, ondeleted, onstale, oninstead, onclose }: Props = $props();

  // Der Dialog zeigt den Termin so, wie er beim Öffnen war: Wird er nicht mehr gefunden, lädt die Seite dahinter ohne Titel neu.
  let shown = $state({ title: "", when: "", cancelled: false });
  let busy = $state(false);
  let failed = $state(false);
  let gone = $state(false);
  let failedAlert = $state<HTMLElement>();
  // Schließt die Person den Dialog während des Löschens, gehört die späte Antwort zu einem früheren Öffnen.
  let session = 0;

  $effect(() => {
    if (!open) return;
    untrack(() => {
      session += 1;
      shown = { title, when, cancelled };
      busy = false;
      failed = false;
      gone = false;
      // Der Fokus gehört nicht auf den Gefahr-Button: Enter soll das Löschen nicht von selbst bestätigen.
      void tick().then(() => document.querySelector<HTMLElement>("[data-delete-keep]")?.focus());
    });
  });

  async function confirm() {
    if (busy) return;
    busy = true;
    failed = false;
    const mine = session;
    const result = await deleteAppointment(id);
    if (mine !== session) return;
    if (result.kind === "deleted") {
      await ondeleted();
      return;
    }
    busy = false;
    if (result.kind === "gone") {
      gone = true;
      onstale();
    } else {
      failed = true;
    }
    await tick();
    if (result.kind === "failed") failedAlert?.focus();
    else document.querySelector<HTMLElement>("[data-delete-close]")?.focus();
  }
</script>

<Dialog bind:open stackedActions title={t("appointment-delete-title", { title: shown.title })} {busy} {onclose}>
  {#if gone}
    <Alert variant="warning">{t("appointment-gone")}</Alert>
  {:else}
    <div class="body">
      <p class="when">{shown.when}</p>
      <p>{t(shown.cancelled ? "appointment-delete-text-cancelled" : "appointment-delete-text")}</p>
      {#if !shown.cancelled}
        <p class="note">{t("appointment-delete-instead")}</p>
        <div>
          <button type="button" class="instead" disabled={busy} onclick={oninstead}><Icon icon={Ban} size="sm" />{t("appointment-delete-cancel")}</button>
        </div>
      {/if}
      {#if failed}<Alert variant="danger" bind:ref={failedAlert}>{t("appointment-delete-error")}</Alert>{/if}
    </div>
  {/if}
  {#snippet primaryAction()}
    {#if gone}
      <Button variant="secondary" data-delete-close onclick={() => (open = false)}>{t("dialog-close")}</Button>
    {:else}
      <Button variant="danger" loading={busy} onclick={confirm}>
        {#if busy}
          {t("button-loading")}
        {:else}
          <span class="with-icon"><Icon icon={Trash2} />{t("appointment-delete-submit")}</span>
        {/if}
      </Button>
    {/if}
  {/snippet}
  {#snippet secondaryAction()}
    {#if !gone}
      <Button variant="secondary" disabled={busy} data-delete-keep onclick={() => (open = false)}>{t("button-cancel")}</Button>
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

  .when {
    font-size: var(--typography-body-m-semibold-font-size);
    line-height: var(--typography-body-m-semibold-line-height);
    font-weight: var(--typography-body-m-semibold-font-weight);
  }

  .note {
    color: var(--text-secondary);
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
  }

  .instead {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    min-height: var(--size-control);
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--text-brand);
    font-family: var(--typography-nav-font-family), sans-serif;
    font-size: var(--typography-nav-font-size);
    font-weight: var(--typography-nav-font-weight);
    cursor: pointer;
  }

  .instead:hover:not(:disabled) {
    text-decoration: underline;
  }

  .instead:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
    border-radius: var(--radius-md);
  }

  .instead:disabled {
    color: var(--text-muted);
    cursor: default;
  }

  .with-icon {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
  }
</style>
