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
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
    min-height: var(--size-control);
    min-width: var(--size-control);
    padding: var(--space-2) var(--space-5);
    border: 0;
    border-radius: var(--radius-full);
    font-family: var(--typography-nav-font-family), sans-serif;
    font-size: var(--typography-nav-font-size);
    line-height: var(--typography-nav-line-height);
    font-weight: var(--typography-nav-font-weight);
    text-align: center;
    text-decoration: none;
    cursor: pointer;
  }

  .primary {
    background: var(--brand-primary);
    color: var(--text-on-brand);
    box-shadow: var(--shadow-glow);
  }

  .secondary {
    background: var(--bg-surface);
    color: var(--text-brand);
    box-shadow: inset 0 0 0 2px var(--border-brand);
  }

  /* Gefahr bleibt bei K-012 Regel 9: Fläche bg.danger, kein Glühen. */
  .danger {
    background: var(--bg-danger);
    color: var(--text-on-brand);
  }

  .button:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }

  button:disabled:not([aria-busy="true"]) {
    background: var(--bg-muted);
    color: var(--text-muted);
    box-shadow: none;
    cursor: not-allowed;
  }

  button[aria-busy="true"] {
    background: var(--bg-brand-subtle);
    color: var(--text-brand);
    box-shadow: none;
    cursor: progress;
  }

  @media (prefers-reduced-motion: no-preference) {
    /* Keine Überblendung der Farben: Beim Wechsel von deaktiviert zu aktiv sprang `color` sofort und der Hintergrund lief nach, kurz mit zu wenig Kontrast. */
    .button {
      transition:
        box-shadow var(--motion-duration-short) var(--motion-easing-standard),
        transform var(--motion-duration-short) var(--motion-easing-standard);
    }

    .primary:not(:disabled):hover {
      transform: translateY(-2px);
    }
  }
</style>
