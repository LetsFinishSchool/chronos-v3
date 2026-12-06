<script lang="ts">
  import type { Snippet } from "svelte";

  type Props = {
    variant?: "neutral" | "brand" | "success" | "warning" | "danger";
    children: Snippet;
  };

  let { variant = "neutral", children }: Props = $props();
</script>

<span class="badge {variant}">{@render children()}</span>

<style>
  .badge {
    display: inline-block;
    padding: var(--space-1) var(--space-3);
    border-radius: var(--radius-full);
    font-size: var(--typography-body-s-semibold-font-size);
    line-height: var(--typography-body-s-semibold-line-height);
    font-weight: var(--typography-body-s-semibold-font-weight);
  }

  .neutral {
    background: var(--bg-muted);
    color: var(--text-secondary);
  }

  .brand {
    background: var(--bg-brand-subtle);
    color: var(--text-brand);
  }

  .success {
    background: var(--bg-success-subtle);
    color: var(--text-success);
  }

  .warning {
    background: var(--bg-warning-subtle);
    color: var(--text-warning);
  }

  .danger {
    background: var(--bg-danger-subtle);
    color: var(--text-danger);
  }
</style>
