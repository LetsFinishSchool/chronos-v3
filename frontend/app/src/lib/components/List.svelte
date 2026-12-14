<script lang="ts" generics="T">
  import type { Snippet } from "svelte";
  import { t } from "#lib/i18n";

  type Props = {
    items: readonly T[];
    item: Snippet<[T]>;
    emptyText: string;
    loading?: boolean;
  };

  let { items, item, emptyText, loading = false }: Props = $props();
</script>

<ul class="list" aria-busy={loading ? "true" : undefined}>
  {#if loading}
    <li class="state">
      <span role="status">{t("list-loading")}</span>
      <span class="bar" aria-hidden="true"></span>
    </li>
  {:else if items.length === 0}
    <li class="state">{emptyText}</li>
  {:else}
    {#each items as entry}
      <li class="row">{@render item(entry)}</li>
    {/each}
  {/if}
</ul>

<style>
  .list {
    box-sizing: border-box;
    max-width: var(--size-text-max);
    margin: 0;
    padding: 0;
    list-style: none;
    background: var(--bg-surface);
    border: 1px solid var(--border-default);
    border-radius: var(--radius-xl);
    box-shadow: var(--shadow-glow);
    overflow: hidden;
    color: var(--text-primary);
    font-size: var(--typography-body-m-regular-font-size);
    line-height: var(--typography-body-m-regular-line-height);
  }

  li {
    padding: var(--space-2) var(--space-4);
  }

  li + li {
    border-top: 1px solid var(--border-default);
  }

  .state {
    color: var(--text-muted);
  }

  .list[aria-busy="true"] .state {
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
  }

  .bar {
    display: block;
    height: var(--space-3);
    margin-top: var(--space-2);
    background: var(--bg-muted);
    border-radius: var(--radius-full);
  }

  @media (prefers-reduced-motion: no-preference) {
    .bar {
      background: linear-gradient(90deg, var(--bg-muted) 0%, var(--bg-surface) 50%, var(--bg-muted) 100%) 0 0 / 200% 100%;
      animation: shimmer 1.4s linear infinite;
    }
  }

  @keyframes shimmer {
    to {
      background-position: -200% 0;
    }
  }
</style>
