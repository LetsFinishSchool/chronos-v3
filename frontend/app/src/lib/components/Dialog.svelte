<script lang="ts">
  import { X } from "@lucide/svelte";
  import type { Snippet } from "svelte";
  import { MediaQuery } from "svelte/reactivity";
  import { t } from "#lib/i18n";
  import Icon from "./Icon.svelte";

  type Common = {
    open?: boolean;
    title: string;
    onclose?: () => void;
    children: Snippet;
    busy?: boolean;
  };
  // Gestapelt ändert sich die Reihenfolge der Aktionen im DOM je Breite (Fokusreihenfolge, WCAG 2.4.3), deshalb zwei Snippets statt einem.
  type Props = Common &
    (
      | { stackedActions?: false; actions?: Snippet; primaryAction?: undefined; secondaryAction?: undefined }
      | { stackedActions: true; primaryAction: Snippet; secondaryAction: Snippet; actions?: undefined }
    );

  let { open = $bindable(false), title, onclose, children, busy = false, ...rest }: Props = $props();

  // 768 px ist breakpoint.tablet; Variablen gelten in Media Queries nicht. Ohne Browser gilt Mobil.
  const tablet = new MediaQuery("min-width: 768px", false);

  const id = $props.id();
  const titleId = `${id}-title`;
  let dialog = $state<HTMLDialogElement>();

  $effect(() => {
    if (!dialog) return;
    if (open && !dialog.open) dialog.showModal();
    else if (!open && dialog.open) dialog.close();
  });

  // Escape löst `cancel` aus; ohne preventDefault schließt der Browser den laufenden Dialog.
  function handleCancel(event: Event) {
    if (busy) event.preventDefault();
  }

  // Das Ereignis kommt bei jedem Schließen: Escape, Schließen-Button, Aktionen und `open = false`.
  function handleClose() {
    // Chromium schließt beim zweiten Escape ohne Zwischenaktion trotz preventDefault ohne `cancel`.
    // Steht `open` noch auf true, kam das Schließen nicht vom Aufrufer; dann bleibt der Dialog offen.
    if (busy && open) {
      dialog?.showModal();
      return;
    }
    open = false;
    onclose?.();
  }
</script>

<dialog bind:this={dialog} aria-labelledby={titleId} onclose={handleClose} oncancel={handleCancel}>
  <div class="head">
    <h2 id={titleId}>{title}</h2>
    <button type="button" class="close" disabled={busy} onclick={() => dialog?.close()} aria-label={t("dialog-close")}>
      <Icon icon={X} size="lg" />
    </button>
  </div>
  <div class="body">{@render children()}</div>
  {#if rest.stackedActions}
    <div class="actions stacked">
      {#if tablet.current}
        {@render rest.secondaryAction()}
        {@render rest.primaryAction()}
      {:else}
        {@render rest.primaryAction()}
        {@render rest.secondaryAction()}
      {/if}
    </div>
  {:else if rest.actions}
    <div class="actions">{@render rest.actions()}</div>
  {/if}
</dialog>

<style>
  dialog {
    box-sizing: border-box;
    width: 100%;
    max-width: 100%;
    padding: var(--space-6);
    border: 1px solid var(--border-default);
    border-inline-width: 0;
    border-radius: 0;
    background: var(--bg-surface);
    color: var(--text-primary);
    box-shadow: var(--shadow-lg);
  }

  /* 768 px ist breakpoint.tablet; Variablen gelten in Media Queries nicht. */
  @media (min-width: 768px) {
    dialog {
      width: var(--size-text-max);
      max-width: calc(100% - 2 * var(--space-4));
      border-inline-width: 1px;
      border-radius: var(--radius-lg);
    }
  }

  .head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--space-2);
  }

  h2 {
    min-width: 0;
    margin: 0;
    font-size: var(--typography-heading-h2-font-size);
    line-height: var(--typography-heading-h2-line-height);
    font-weight: var(--typography-heading-h2-font-weight);
    overflow-wrap: anywhere;
  }

  .close {
    flex: none;
    box-sizing: border-box;
    width: var(--space-10);
    height: var(--space-10);
    border: 1px solid var(--border-control);
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--text-secondary);
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 0;
    cursor: pointer;
  }

  .close:disabled {
    background: var(--bg-muted);
    border-color: var(--border-default);
    color: var(--text-muted);
    cursor: not-allowed;
  }

  .close:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }

  .body {
    margin-top: var(--space-3);
    color: var(--text-secondary);
    font-size: var(--typography-body-m-regular-font-size);
    line-height: var(--typography-body-m-regular-line-height);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: var(--space-2);
    margin-top: var(--space-6);
  }

  /* Mobil untereinander in voller Breite; ab Tablet gilt wieder .actions. */
  @media (max-width: 767.98px) {
    .stacked {
      flex-direction: column;
      flex-wrap: nowrap;
      align-items: stretch;
    }

    .stacked :global(.button) {
      width: 100%;
      overflow-wrap: anywhere;
    }
  }
</style>
