<script lang="ts">
  import { CircleCheck, CircleX, Info, TriangleAlert, X } from "@lucide/svelte";
  import type { LucideIcon } from "@lucide/svelte";
  import type { Snippet } from "svelte";
  import { t } from "#lib/i18n";
  import Icon from "./Icon.svelte";
  import IconButton from "./IconButton.svelte";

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
    <span class="close">
      <IconButton label={t("alert-close")} onclick={onclose}><Icon icon={X} size="lg" /></IconButton>
    </span>
  {/if}
</div>

<style>
  .alert {
    box-sizing: border-box;
    display: flex;
    align-items: flex-start;
    gap: var(--space-3);
    max-width: var(--size-text-max);
    padding: var(--space-3) var(--space-3) var(--space-3) var(--space-4);
    border: 1px solid var(--border-default);
    border-radius: var(--radius-lg);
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
    border-color: var(--status-warning);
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

  /* Der 44-px-Knopf ragt über das Polster hinaus, damit die Meldung nicht höher wird. */
  .close {
    flex: none;
    display: flex;
    margin: calc(-1 * var(--space-3)) calc(-1 * var(--space-2)) calc(-1 * var(--space-3)) 0;
  }
</style>
