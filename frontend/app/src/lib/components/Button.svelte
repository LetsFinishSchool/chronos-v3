<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HTMLButtonAttributes } from "svelte/elements";

  type Props = Omit<HTMLButtonAttributes, "children" | "disabled" | "class"> & {
    variant?: "primary" | "secondary" | "danger";
    disabled?: boolean;
    loading?: boolean;
    children: Snippet;
  };

  let { variant = "primary", disabled = false, loading = false, type = "button", children, ...rest }: Props = $props();
</script>

<button {...rest} {type} class={variant} disabled={disabled || loading} aria-busy={loading ? "true" : undefined}>
  {@render children()}
</button>

<style>
  button {
    box-sizing: border-box;
    min-height: var(--space-10);
    min-width: var(--space-10);
    padding: var(--space-2) var(--space-4);
    border: 1px solid transparent;
    border-radius: var(--radius-md);
    font-family: inherit;
    font-size: var(--typography-body-m-semibold-font-size);
    line-height: var(--typography-body-m-semibold-line-height);
    font-weight: var(--typography-body-m-semibold-font-weight);
    cursor: pointer;
  }

  .primary {
    background: var(--brand-primary);
    color: var(--text-on-brand);
  }

  .secondary {
    background: var(--bg-surface);
    border-color: var(--border-brand);
    color: var(--text-brand);
  }

  /* Bewusste Abweichung vom Wireframe: status.danger verfehlt im Dunkelmodus den Kontrast (wiki/proposals/2026-12-04-gefahr-button-dunkel.md). */
  .danger {
    background: var(--border-danger);
    color: var(--text-on-brand);
  }

  button:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }

  /* Laden behält die Farben der Variante; nur Deaktiviertes wird grau (Wireframe S105). */
  button:disabled:not([aria-busy="true"]) {
    background: var(--bg-muted);
    border-color: var(--border-default);
    color: var(--text-muted);
    cursor: not-allowed;
  }

  button[aria-busy="true"] {
    cursor: progress;
  }
</style>
