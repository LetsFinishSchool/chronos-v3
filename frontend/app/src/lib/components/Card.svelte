<script lang="ts">
  import type { Snippet } from "svelte";

  type Props = {
    title: string;
    level?: 2 | 3 | 4 | 5 | 6;
    children: Snippet;
    action?: Snippet;
  };

  let { title, level = 3, children, action }: Props = $props();
</script>

<article class="card">
  <svelte:element this={`h${level}`} class="title">{title}</svelte:element>
  <div class="body">{@render children()}</div>
  {#if action}
    <div class="action">{@render action()}</div>
  {/if}
</article>

<style>
  .card {
    box-sizing: border-box;
    max-width: var(--size-text-max);
    padding: var(--space-4);
    background: var(--bg-surface);
    border: 1px solid var(--border-default);
    border-radius: var(--radius-xl);
    box-shadow: var(--shadow-glow);
  }

  .title {
    margin: 0 0 var(--space-2);
    color: var(--text-primary);
    font-family: var(--typography-heading-h3-font-family), sans-serif;
    font-size: var(--typography-heading-h3-font-size);
    line-height: var(--typography-heading-h3-line-height);
    font-weight: var(--typography-heading-h3-font-weight);
  }

  .body {
    color: var(--text-secondary);
    font-size: var(--typography-body-m-regular-font-size);
    line-height: var(--typography-body-m-regular-line-height);
  }

  .action {
    margin-top: var(--space-4);
  }
</style>
