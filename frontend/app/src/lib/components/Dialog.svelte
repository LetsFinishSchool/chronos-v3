<script lang="ts">
  import { X } from "@lucide/svelte";
  import type { Snippet } from "svelte";
  import { t } from "#lib/i18n";
  import Icon from "./Icon.svelte";

  type Props = {
    open?: boolean;
    title: string;
    onclose?: () => void;
    children: Snippet;
    actions?: Snippet;
  };

  let { open = $bindable(false), title, onclose, children, actions }: Props = $props();

  const id = $props.id();
  const titleId = `${id}-title`;
  let dialog = $state<HTMLDialogElement>();

  $effect(() => {
    if (!dialog) return;
    if (open && !dialog.open) dialog.showModal();
    else if (!open && dialog.open) dialog.close();
  });

  // Das Ereignis kommt bei jedem Schließen: Escape, Schließen-Button, Aktionen und `open = false`.
  function handleClose() {
    open = false;
    onclose?.();
  }
</script>

<dialog bind:this={dialog} aria-labelledby={titleId} onclose={handleClose}>
  <div class="head">
    <h2 id={titleId}>{title}</h2>
    <button type="button" class="close" onclick={() => dialog?.close()} aria-label={t("dialog-close")}>
      <Icon icon={X} size="lg" />
    </button>
  </div>
  <div class="body">{@render children()}</div>
  {#if actions}
    <div class="actions">{@render actions()}</div>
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
</style>
