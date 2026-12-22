<script lang="ts">
  import { X } from "@lucide/svelte";
  import type { Snippet } from "svelte";
  import { MediaQuery } from "svelte/reactivity";
  import { t } from "#lib/i18n";
  import Icon from "./Icon.svelte";
  import IconButton from "./IconButton.svelte";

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
      | { stackedActions: true; alwaysStacked?: boolean; primaryAction: Snippet; secondaryAction: Snippet; actions?: undefined }
    );

  let { open = $bindable(false), title, onclose, children, busy = false, ...rest }: Props = $props();

  // 768 px ist breakpoint.tablet; Variablen gelten in Media Queries nicht. Ohne Browser gilt Mobil.
  const tablet = new MediaQuery("min-width: 768px", false);
  // `alwaysStacked`: Die Hauptaktion ist so lang, dass sie auch im Dialog nicht neben „Abbrechen“ passt (Wireframe S12).
  const column = $derived(rest.stackedActions && (rest.alwaysStacked || !tablet.current));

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
  <span class="handle" aria-hidden="true"></span>
  <div class="head">
    <h2 id={titleId}>{title}</h2>
    <IconButton label={t("dialog-close")} disabled={busy} onclick={() => dialog?.close()}><Icon icon={X} size="lg" /></IconButton>
  </div>
  <div class="body">{@render children()}</div>
  {#if rest.stackedActions}
    <div class="actions stacked" class:column>
      {#if !column}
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
  /* Unter 768 px ein Bottom Sheet am unteren Rand, darüber mittig (Entwurf Lagerfeuer). */
  dialog {
    box-sizing: border-box;
    width: 100%;
    max-width: 100%;
    margin: auto 0 0;
    padding: var(--space-3) var(--space-5) calc(var(--space-6) + env(safe-area-inset-bottom));
    border: 0;
    border-radius: var(--radius-2xl) var(--radius-2xl) 0 0;
    background: var(--bg-surface);
    color: var(--text-primary);
    box-shadow: var(--shadow-lg);
  }

  /* Hohe Formulare scrollen im Inhalt; Titel und Aktionen bleiben stehen (Wireframe S14). `display` nur offen, sonst bliebe der geschlossene Dialog sichtbar. */
  dialog[open] {
    display: flex;
    flex-direction: column;
    max-height: calc(100dvh - var(--space-12));
  }

  dialog::backdrop {
    background: var(--overlay-scrim);
  }

  .handle {
    display: block;
    width: var(--space-10);
    height: var(--space-1);
    margin: 0 auto var(--space-3);
    border-radius: var(--radius-full);
    background: var(--border-control);
  }

  /* 768 px ist breakpoint.tablet; Variablen gelten in Media Queries nicht. */
  @media (min-width: 768px) {
    dialog {
      width: var(--size-text-max);
      max-width: calc(100% - 2 * var(--space-4));
      margin: auto;
      padding: var(--space-6);
      border-radius: var(--radius-2xl);
    }

    .handle {
      display: none;
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    dialog[open] {
      animation: sheet-in var(--motion-duration-medium) var(--motion-easing-soft);
    }
  }

  @media (prefers-reduced-motion: no-preference) and (min-width: 768px) {
    dialog[open] {
      animation-name: dialog-in;
    }
  }

  @keyframes sheet-in {
    from {
      opacity: 0;
      transform: translateY(32px);
    }
  }

  @keyframes dialog-in {
    from {
      opacity: 0;
      transform: scale(0.96);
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
    font-family: var(--typography-heading-h2-font-family), sans-serif;
    font-size: var(--typography-heading-h2-font-size);
    line-height: var(--typography-heading-h2-line-height);
    font-weight: var(--typography-heading-h2-font-weight);
    overflow-wrap: anywhere;
  }

  /* Der Innenabstand hält den Fokusring der Felder am Rand sichtbar, der Außenabstand gleicht ihn aus. */
  .body {
    min-height: 0;
    margin: calc(var(--space-3) - var(--space-1)) calc(-1 * var(--space-1)) 0;
    padding: var(--space-1);
    overflow-y: auto;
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

  .column {
    flex-direction: column;
    flex-wrap: nowrap;
    align-items: stretch;
  }

  .column :global(.button) {
    width: 100%;
    overflow-wrap: anywhere;
  }
</style>
