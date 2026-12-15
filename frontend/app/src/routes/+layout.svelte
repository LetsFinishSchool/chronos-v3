<script lang="ts">
  import { page } from "$app/state";
  import { onMount } from "svelte";
  import Router from "#lib/router/Router.svelte";
  import AuthShell from "#lib/shell/AuthShell.svelte";
  import "#lib/tokens/tokens.css";
  import "#lib/tokens/fonts.css";

  let { children } = $props();

  // Die Ladehülle aus app.html bleibt sonst neben der gemounteten Seite stehen.
  onMount(() => document.getElementById("shell")?.remove());
</script>

<Router />
<AuthShell pathname={page.url.pathname}>{@render children()}</AuthShell>

<style>
  :global(body) {
    margin: 0;
    background: var(--bg-page);
    color: var(--text-primary);
    font-family: var(--typography-family), sans-serif;
    font-size: var(--typography-body-m-regular-font-size);
    line-height: var(--typography-body-m-regular-line-height);
  }

  :global(main) {
    box-sizing: border-box;
    max-width: var(--size-text-max);
    padding: var(--space-8) var(--space-4);
  }

  /* 768 px ist breakpoint.tablet, 1280 px breakpoint.desktop; Variablen gelten in Media Queries nicht. */
  @media (min-width: 768px) {
    :global(main) {
      padding: var(--space-12) var(--space-8);
    }
  }

  @media (min-width: 1280px) {
    :global(main) {
      padding: var(--space-12);
    }
  }

  :global(h1) {
    margin: 0 0 var(--space-4);
    font-family: var(--typography-heading-h1-font-family), sans-serif;
    font-size: var(--typography-heading-h1-font-size);
    line-height: var(--typography-heading-h1-line-height);
    font-weight: var(--typography-heading-h1-font-weight);
  }

  :global(p) {
    margin: 0 0 var(--space-4);
    color: var(--text-secondary);
  }

  :global(a) {
    color: var(--text-brand);
  }

  :global(a:focus-visible) {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
    border-radius: var(--radius-md);
  }
</style>
