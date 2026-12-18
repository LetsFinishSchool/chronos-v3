<script lang="ts">
  import { Ban, Ellipsis, Pencil, Trash2 } from "@lucide/svelte";
  import { tick } from "svelte";
  import Button from "#lib/components/Button.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import IconButton from "#lib/components/IconButton.svelte";
  import { t } from "#lib/i18n";

  type Props = {
    /** Titel des Termins: Die Namen der Aktionen nennen ihn (WCAG 2.5.3). */
    title: string;
    cancelled: boolean;
    onedit: () => void;
    oncancel: () => void;
    ondelete: () => void;
  };

  let { title, cancelled, onedit, oncancel, ondelete }: Props = $props();

  const menuId = $props.id();
  let open = $state(false);
  let menu = $state<HTMLElement>();
  let trigger = $state<HTMLElement>();

  async function toggle() {
    open = !open;
    if (!open) return;
    await tick();
    items()[0]?.focus();
  }

  function items(): HTMLElement[] {
    return [...(menu?.querySelectorAll<HTMLElement>("[role=menuitem]") ?? [])];
  }

  function close(returnFocus: boolean) {
    open = false;
    if (returnFocus) trigger?.querySelector("button")?.focus();
  }

  function choose(action: () => void) {
    close(false);
    action();
  }

  function keydown(event: KeyboardEvent) {
    if (!open) return;
    if (event.key === "Escape") {
      event.preventDefault();
      close(true);
    } else if (event.key === "Tab") {
      close(false);
    } else if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      const entries = items();
      const next = entries.indexOf(document.activeElement as HTMLElement) + (event.key === "ArrowDown" ? 1 : -1);
      entries[(next + entries.length) % entries.length]?.focus();
    }
  }
</script>

<svelte:window
  onclick={(event) => {
    if (open && !(event.target as Element).closest("[data-appointment-more], [data-appointment-menu]")) close(false);
  }}
  onkeydown={keydown}
/>

<div class="actions">
  {#if !cancelled}
    <Button variant="secondary" aria-label={t("appointment-edit-named", { title })} data-appointment-edit onclick={onedit}>
      <span class="edit"><Icon icon={Pencil} /><span class="label">{t("appointment-edit")}</span></span>
    </Button>
  {/if}
  <span class="more" bind:this={trigger}>
    <IconButton
      label={t("appointment-more-named", { title })}
      aria-haspopup="menu"
      aria-expanded={open}
      aria-controls={open ? menuId : undefined}
      data-appointment-more
      onclick={toggle}
    >
      <Icon icon={Ellipsis} size="lg" />
    </IconButton>
  </span>
  {#if open}
    <div id={menuId} class="menu" role="menu" aria-label={t("appointment-more-named", { title })} data-appointment-menu bind:this={menu}>
      <!-- `aria-disabled` statt `disabled`: Der Eintrag bleibt für Hilfstechnik erreichbar und löst nichts aus. -->
      <button
        type="button"
        role="menuitem"
        class="item"
        aria-disabled={cancelled ? "true" : undefined}
        onclick={() => !cancelled && choose(oncancel)}
      >
        <Icon icon={Ban} size="lg" />
        <span class="text">
          <span class="name">{t("appointment-menu-cancel")}</span>
          <span class="hint">{t(cancelled ? "appointment-menu-cancel-done" : "appointment-menu-cancel-hint")}</span>
        </span>
      </button>
      <button type="button" role="menuitem" class="item" onclick={() => choose(ondelete)}>
        <Icon icon={Trash2} size="lg" />
        <span class="text">
          <span class="name">{t("appointment-menu-delete")}</span>
          <span class="hint">{t("appointment-menu-delete-hint")}</span>
        </span>
      </button>
    </div>
  {/if}
</div>

<style>
  .actions {
    position: relative;
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  .more {
    display: flex;
  }

  .edit {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
  }

  /* Mobil nur das Symbol; der Name steht im aria-label. */
  .label {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  /* 768 px ist breakpoint.tablet; Variablen gelten in Media Queries nicht. */
  @media (min-width: 768px) {
    .label {
      position: static;
      width: auto;
      height: auto;
      overflow: visible;
      clip-path: none;
      white-space: normal;
    }
  }

  /* Breite 280 px ohne Token (Wireframe S15, wie die Breite des Konto-Menüs). */
  .menu {
    position: absolute;
    z-index: 40;
    top: calc(100% + var(--space-1));
    right: 0;
    box-sizing: border-box;
    width: min(280px, calc(100vw - 2 * var(--space-4)));
    padding: var(--space-2);
    border: 1px solid var(--border-default);
    border-radius: var(--radius-xl);
    background: var(--bg-surface);
    box-shadow: var(--shadow-lg);
  }

  .item {
    box-sizing: border-box;
    display: flex;
    align-items: flex-start;
    gap: var(--space-3);
    width: 100%;
    min-height: var(--size-control);
    padding: var(--space-2);
    border: 0;
    border-radius: var(--radius-lg);
    background: transparent;
    color: var(--text-primary);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  .item :global(svg) {
    margin-top: var(--space-1);
    color: var(--text-brand);
  }

  .item:hover {
    background: var(--bg-muted);
  }

  .item:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }

  .item[aria-disabled="true"] {
    color: var(--text-muted);
    cursor: default;
  }

  .item[aria-disabled="true"]:hover {
    background: transparent;
  }

  .item[aria-disabled="true"] :global(svg) {
    color: var(--text-muted);
  }

  .text {
    display: grid;
    min-width: 0;
  }

  .name {
    font-family: var(--typography-nav-font-family), sans-serif;
    font-size: var(--typography-nav-font-size);
    font-weight: var(--typography-nav-font-weight);
  }

  .hint {
    color: var(--text-secondary);
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
  }

  .item[aria-disabled="true"] .hint {
    color: var(--text-muted);
  }
</style>
