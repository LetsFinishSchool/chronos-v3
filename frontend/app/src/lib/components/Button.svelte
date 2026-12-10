<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HTMLAnchorAttributes, HTMLButtonAttributes } from "svelte/elements";

  type Common = { variant?: "primary" | "secondary" | "danger"; children: Snippet };
  type ButtonProps = Common &
    Omit<HTMLButtonAttributes, "children" | "disabled" | "class"> & { href?: undefined; disabled?: boolean; loading?: boolean };
  // Eine Navigation ist ein Link: Er sieht aus wie ein Button, bleibt aber für Tastatur und Hilfstechnik ein Link.
  type LinkProps = Common & Omit<HTMLAnchorAttributes, "children" | "class" | "href"> & { href: string };
  type Props = ButtonProps | LinkProps;

  let { variant = "primary", children, ...rest }: Props = $props();
</script>

{#if rest.href !== undefined}
  {@const { href, ...anchor } = rest as Omit<LinkProps, keyof Common>}
  <a {...anchor} {href} class="button {variant}">{@render children()}</a>
{:else}
  {@const { disabled = false, loading = false, type = "button", ...attributes } = rest as Omit<ButtonProps, keyof Common>}
  <button {...attributes} {type} class="button {variant}" disabled={disabled || loading} aria-busy={loading ? "true" : undefined}>
    {@render children()}
  </button>
{/if}

<style>
  .button {
    box-sizing: border-box;
    display: inline-block;
    text-align: center;
    text-decoration: none;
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

  /* Ein Link zentriert seinen Text nicht von selbst wie ein button; min-height braucht dafür Flex. */
  a.button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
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

  .danger {
    background: var(--bg-danger);
    color: var(--text-on-brand);
  }

  .button:focus-visible {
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
