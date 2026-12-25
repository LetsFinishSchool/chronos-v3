<script lang="ts">
  import { Ban, Clock, Info, MapPin, RefreshCw, Trash2, type Icon as LucideIconType } from "@lucide/svelte";
  import type { Snippet } from "svelte";
  import { t } from "#lib/i18n";
  import Icon from "./Icon.svelte";

  const SYSTEM_ICONS = { moved: Clock, place: MapPin, cancelled: Ban, reinstated: RefreshCw } satisfies Record<string, typeof LucideIconType>;

  type Common = {
    /** Anzeigezeit der Person; Systemnachrichten zu Terminzeiten nennen die Zeitzone des Termins selbst. */
    time?: string;
    /** Maschinenlesbare Zeit für das time-Element. */
    datetime?: string;
  };

  type Props = Common &
    (
      | { variant: "other"; name?: string; reported?: boolean; menu?: Snippet; children: Snippet }
      | { variant: "own"; reported?: boolean; menu?: Snippet; children: Snippet }
      | { variant: "deleted" }
      | { variant: "system"; kind: keyof typeof SYSTEM_ICONS; children: Snippet }
    );

  let props: Props = $props();

  const id = $props.id();
  const reportedId = `${id}-reported`;
  const bubbleVariant = $derived(props.variant === "other" || props.variant === "own" ? props : undefined);
</script>

{#snippet timeTag(extra: string)}
  {#if props.time}
    <time class={extra} datetime={props.datetime}>{props.time}</time>
  {/if}
{/snippet}

{#if bubbleVariant}
  <div class="row {bubbleVariant.variant}">
    <div class="stack">
      <div class="bubble" aria-describedby={bubbleVariant.reported ? reportedId : undefined}>
        <div class="head">
          <span class="name">{bubbleVariant.variant === "own" ? t("message-own") : (bubbleVariant.name || t("message-unknown"))}</span>
          {@render timeTag("time")}
        </div>
        <div class="text">{@render bubbleVariant.children()}</div>
      </div>
      {#if bubbleVariant.reported}
        <p id={reportedId} class="reported">
          <Icon icon={Info} size="sm" />
          <span>{t("message-reported")}</span>
        </p>
      {/if}
    </div>
    {#if bubbleVariant.menu}
      <div class="menu">{@render bubbleVariant.menu()}</div>
    {/if}
  </div>
{:else if props.variant === "deleted"}
  <div class="deleted">
    <Icon icon={Trash2} size="sm" />
    <span>{t("message-deleted")}</span>
  </div>
{:else if props.variant === "system"}
  <div class="system">
    <p class="system-text">
      <Icon icon={SYSTEM_ICONS[props.kind]} size="sm" />
      <span>{@render props.children()}</span>
    </p>
    {@render timeTag("system-time")}
  </div>
{/if}

<style>
  .row {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
  }

  .own {
    flex-direction: row-reverse;
  }

  .stack {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-width: 0;
    max-width: calc(100% - var(--size-control) - var(--space-2));
  }

  .own .stack {
    align-items: flex-end;
  }

  .bubble {
    box-sizing: border-box;
    max-width: var(--size-text-max);
    padding: var(--space-3);
    border: 1px solid var(--border-default);
    border-radius: var(--radius-xl);
    background: var(--bg-surface);
    color: var(--text-primary);
  }

  .own .bubble {
    border-color: var(--border-brand);
    background: var(--bg-brand-subtle);
  }

  .head {
    display: flex;
    flex-wrap: wrap;
    column-gap: var(--space-2);
    margin-bottom: var(--space-1);
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
  }

  .name {
    font-weight: var(--typography-weight-bold);
    overflow-wrap: anywhere;
  }

  .time {
    color: var(--text-secondary);
  }

  .text {
    font-size: var(--typography-body-m-regular-font-size);
    line-height: var(--typography-body-m-regular-line-height);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  .menu {
    flex: none;
  }

  .reported {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
  }

  .reported :global(svg) {
    margin-top: calc((var(--typography-body-s-regular-line-height) - var(--size-icon-sm)) / 2);
  }

  .deleted {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    box-sizing: border-box;
    width: fit-content;
    max-width: 100%;
    padding: var(--space-2) var(--space-3);
    border: 1px solid var(--border-default);
    border-radius: var(--radius-xl);
    background: var(--bg-muted);
    color: var(--text-muted);
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
  }

  .system {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
  }

  .system-text {
    display: flex;
    align-items: flex-start;
    justify-content: center;
    gap: var(--space-2);
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
  }

  .system-text :global(svg) {
    margin-top: calc((var(--typography-body-s-regular-line-height) - var(--size-icon-sm)) / 2);
    color: var(--text-muted);
  }

  .system-time {
    color: var(--text-muted);
    font-size: var(--typography-caption-font-size);
    line-height: var(--typography-caption-line-height);
  }
</style>
