<script lang="ts">
  import type { Snippet } from "svelte";
  import { t } from "#lib/i18n";

  type Variant = "info" | "success" | "warning" | "danger";

  type Props = {
    variant?: Variant;
    onclose?: () => void;
    children: Snippet;
  };

  let { variant = "info", onclose, children }: Props = $props();

  // Platzhalter, bis ein Symbolsatz festgelegt ist (Wireframe S105).
  const symbols: Record<Variant, string> = { info: "i", success: "✓", warning: "!", danger: "!" };
  const urgent = $derived(variant === "warning" || variant === "danger");
</script>

<div class="alert {variant}" role={urgent ? "alert" : "status"}>
  <span class="symbol" aria-hidden="true">{symbols[variant]}</span>
  <div class="text">{@render children()}</div>
  {#if onclose}
    <button type="button" class="close" onclick={onclose} aria-label={t("alert-close")}>
      <span aria-hidden="true">×</span>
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

  .symbol {
    flex: none;
    width: var(--space-6);
    height: var(--space-6);
    text-align: center;
    font-weight: var(--typography-body-m-semibold-font-weight);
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
    font-family: inherit;
    font-size: var(--typography-heading-h3-font-size);
    line-height: 1;
    cursor: pointer;
  }

  .close:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }
</style>
