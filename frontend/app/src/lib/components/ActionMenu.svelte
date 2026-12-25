<script lang="ts">
  import { Ellipsis, type LucideIcon } from "@lucide/svelte";
  import { tick } from "svelte";
  import Icon from "./Icon.svelte";
  import IconButton from "./IconButton.svelte";

  type Item = {
    label: string;
    onselect: () => void;
    hint?: string;
    icon?: LucideIcon;
    disabled?: boolean;
    destructive?: boolean;
  };

  type Props = {
    /** Beschriftung des Buttons für Hilfstechnik; auch der Name des Menüs. */
    label: string;
    items: readonly Item[];
    icon?: LucideIcon;
  };

  let { label, items, icon = Ellipsis }: Props = $props();

  const menuId = $props.id();
  let open = $state(false);
  let menu = $state<HTMLElement>();
  let anchor = $state<HTMLElement>();

  function entries(): HTMLElement[] {
    return [...(menu?.querySelectorAll<HTMLElement>("[role=menuitem]") ?? [])];
  }

  function button(): HTMLElement | null | undefined {
    return anchor?.querySelector("button");
  }

  // Das Menü liegt im Top-Layer (`popover`), damit kein Container es abschneidet; deshalb wird es selbst an den Button gesetzt.
  // Es folgt dem Button bei Scrollen und Größenänderung; ein Schließen dabei träfe das Scrollen, das der Klick selbst auslöst.
  // Die Abstände liest es aus `scroll-margin`, damit sie als Tokens im CSS stehen.
  function place() {
    const trigger = button();
    if (!open || !menu || !trigger) return;
    const style = getComputedStyle(menu);
    const edge = parseFloat(style.scrollMarginLeft);
    const gap = parseFloat(style.scrollMarginTop);
    const from = trigger.getBoundingClientRect();
    const { width, height } = menu.getBoundingClientRect();
    const left = Math.max(edge, Math.min(from.right - width, window.innerWidth - width - edge));
    const below = from.bottom + gap;
    const top = below + height > window.innerHeight && from.top - gap - height >= 0 ? from.top - gap - height : below;
    menu.style.left = `${left}px`;
    menu.style.top = `${top}px`;
  }

  async function show(focus: "first" | "last") {
    open = true;
    await tick();
    menu?.showPopover();
    place();
    const enabled = entries().filter((el) => el.getAttribute("aria-disabled") !== "true");
    (focus === "first" ? enabled[0] : enabled.at(-1))?.focus();
  }

  function close(returnFocus: boolean) {
    if (!open) return;
    open = false;
    if (returnFocus) button()?.focus();
  }

  function toggle() {
    if (open) close(false);
    else void show("first");
  }

  function choose(item: Item) {
    if (item.disabled) return;
    close(true);
    item.onselect();
  }

  function move(step: number | "first" | "last") {
    const all = entries();
    if (all.length === 0) return;
    const current = all.indexOf(document.activeElement as HTMLElement);
    const next = step === "first" ? 0 : step === "last" ? all.length - 1 : (current + step + all.length) % all.length;
    all[next]?.focus();
  }

  function keydown(event: KeyboardEvent) {
    if (!open) {
      if (event.target === button() && (event.key === "ArrowDown" || event.key === "ArrowUp")) {
        event.preventDefault();
        void show(event.key === "ArrowDown" ? "first" : "last");
      }
      return;
    }
    const keys: Record<string, () => void> = {
      Escape: () => close(true),
      Tab: () => close(false),
      ArrowDown: () => move(1),
      ArrowUp: () => move(-1),
      Home: () => move("first"),
      End: () => move("last"),
    };
    const handle = keys[event.key];
    if (!handle) return;
    // Escape würde sonst auch den umgebenden Dialog schließen; Tab soll den Fokus weiterreichen.
    if (event.key !== "Tab") event.preventDefault();
    handle();
  }

  function pointerdown(event: PointerEvent) {
    if (open && !event.composedPath().some((node) => node === menu || node === anchor)) close(false);
  }
</script>

<svelte:window onkeydown={keydown} onpointerdown={pointerdown} onresize={place} onscrollcapture={place} />

<span class="anchor" bind:this={anchor}>
  <IconButton {label} aria-haspopup="menu" aria-expanded={open} aria-controls={open ? menuId : undefined} onclick={toggle}>
    <Icon {icon} size="lg" />
  </IconButton>
</span>
{#if open}
  <div id={menuId} class="menu" role="menu" aria-label={label} popover="manual" bind:this={menu}>
    {#each items as item}
      <button
        type="button"
        role="menuitem"
        class="item"
        class:destructive={item.destructive}
        aria-disabled={item.disabled ? "true" : undefined}
        onclick={() => choose(item)}
      >
        {#if item.icon}<Icon icon={item.icon} size="lg" />{/if}
        <span class="text">
          <span class="name">{item.label}</span>
          {#if item.hint}<span class="hint">{item.hint}</span>{/if}
        </span>
      </button>
    {/each}
  </div>
{/if}

<style>
  .anchor {
    display: inline-flex;
  }

  /* `scroll-margin` trägt die Abstände zu Rand und Button für `place()`. */
  .menu {
    position: fixed;
    inset: auto;
    margin: 0;
    scroll-margin: var(--space-1) var(--space-4);
    box-sizing: border-box;
    width: max-content;
    min-width: calc(var(--size-control) * 4);
    max-width: calc(100vw - 2 * var(--space-4));
    padding: var(--space-2);
    border: 1px solid var(--border-default);
    border-radius: var(--radius-xl);
    background: var(--bg-surface);
    color: var(--text-primary);
    box-shadow: var(--shadow-lg);
    overflow: visible;
  }

  .item {
    box-sizing: border-box;
    display: flex;
    align-items: flex-start;
    gap: var(--space-3);
    width: 100%;
    min-height: var(--size-control);
    padding: var(--space-2) var(--space-3);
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

  .item:hover:not([aria-disabled="true"]) {
    background: var(--bg-muted);
  }

  .item:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: -2px;
  }

  .item.destructive,
  .item.destructive :global(svg) {
    color: var(--text-danger);
  }

  .item[aria-disabled="true"],
  .item[aria-disabled="true"] :global(svg) {
    color: var(--text-muted);
    cursor: not-allowed;
  }

  .text {
    display: grid;
    min-width: 0;
    align-self: center;
  }

  .name {
    font-family: var(--typography-nav-font-family), sans-serif;
    font-size: var(--typography-nav-font-size);
    font-weight: var(--typography-nav-font-weight);
    overflow-wrap: anywhere;
  }

  .hint {
    color: var(--text-secondary);
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
  }
</style>
