<script lang="ts">
  import { onMount } from "svelte";
  import Router from "#lib/router/Router.svelte";
  import "#lib/tokens/tokens.css";

  let { children } = $props();

  // Die Ladehülle aus app.html bleibt sonst neben der gemounteten Seite stehen.
  onMount(() => document.getElementById("shell")?.remove());
</script>

<Router />
{@render children()}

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
    padding: var(--space-6) var(--space-4);
  }

  :global(h1) {
    margin: 0 0 var(--space-4);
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
