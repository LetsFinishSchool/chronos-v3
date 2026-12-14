<script lang="ts">
  import type { LucideIcon } from "@lucide/svelte";
  import type { Snippet } from "svelte";
  import Icon from "./Icon.svelte";

  type Props = {
    variant?: "neutral" | "brand" | "success" | "warning" | "danger";
    /** Farbe nie allein (K-012 Regel 2): ein Symbol begleitet den Text. */
    icon?: LucideIcon;
    children: Snippet;
  };

  let { variant = "neutral", icon, children }: Props = $props();
</script>

<span class="badge {variant}">
  {#if icon}<Icon {icon} size="sm" />{/if}
  <span>{@render children()}</span>
</span>

<style>
  .badge {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    padding: calc(var(--space-1) / 2) var(--space-3);
    border-radius: var(--radius-full);
    font-size: var(--typography-body-s-semibold-font-size);
    line-height: var(--typography-body-s-semibold-line-height);
    font-weight: var(--typography-body-s-semibold-font-weight);
    white-space: nowrap;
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
