<script lang="ts">
  import { CircleCheck, CircleX, Info, TriangleAlert, X } from "@lucide/svelte";
  import type { LucideIcon } from "@lucide/svelte";
  import type { Snippet } from "svelte";
  import { t } from "#lib/i18n";
  import Icon from "./Icon.svelte";

  type Variant = "info" | "success" | "warning" | "danger";

  type Props = {
    variant?: Variant;
    onclose?: () => void;
    /** Das Element der Meldung, damit eine Seite den Fokus darauf setzen kann (z. B. nach einer Weiterleitung). */
    ref?: HTMLElement;
    children: Snippet;
  };

  let { variant = "info", onclose, ref = $bindable(), children }: Props = $props();

  const symbols: Record<Variant, LucideIcon> = { info: Info, success: CircleCheck, warning: TriangleAlert, danger: CircleX };
  const urgent = $derived(variant === "warning" || variant === "danger");
</script>

<div bind:this={ref} tabindex="-1" class="alert {variant}" role={urgent ? "alert" : "status"}>
  <span class="symbol"><Icon icon={symbols[variant]} size="lg" /></span>
  <div class="text">{@render children()}</div>
  {#if onclose}
    <button type="button" class="close" onclick={onclose} aria-label={t("alert-close")}>
      <Icon icon={X} size="lg" />
    </button>
  {/if}
</div>

<style>
  .alert {
    box-sizing: border-box;
    display: flex;
    align-items: flex-start;
    gap: var(--space-3);
    max-width: var(--size-text-max);
    padding: var(--space-4);
    border: 1px solid var(--border-default);
    border-radius: var(--radius-md);
    color: var(--text-primary);
    font-size: var(--typography-body-m-regular-font-size);
    line-height: var(--typography-body-m-regular-line-height);
  }

  .alert:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }

  .symbol {
    flex: none;
    display: flex;
  }

  .text {
    flex: 1;
    min-width: 0;
  }

  .info {
    background: var(--bg-brand-subtle);
    border-color: var(--border-brand);
  }

  .info .symbol {
    color: var(--text-info);
  }

  .success {
    background: var(--bg-success-subtle);
    border-color: var(--border-success);
  }

  .success .symbol {
    color: var(--text-success);
  }

  .warning {
    background: var(--bg-warning-subtle);
  }

  .warning .symbol {
    color: var(--text-warning);
  }

  .danger {
    background: var(--bg-danger-subtle);
    border-color: var(--border-danger);
  }

  .danger .symbol {
    color: var(--text-danger);
  }

  .close {
    flex: none;
    box-sizing: border-box;
    width: var(--space-10);
    height: var(--space-10);
    margin: calc(-1 * var(--space-2));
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
</style>
