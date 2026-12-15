<script lang="ts">
  import { CircleX } from "@lucide/svelte";
  import Icon from "./Icon.svelte";

  type Props = {
    id: string;
    hint?: string;
    error?: string;
  };

  let { id, hint, error }: Props = $props();
</script>

<p {id} class="message" class:error={!!error}>
  {#if error}
    <span class="symbol"><Icon icon={CircleX} size="sm" /></span>
  {/if}
  <span>{error || hint}</span>
</p>

<style>
  .message {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
  }

  .error {
    color: var(--text-danger);
    font-weight: var(--typography-weight-semibold);
  }

  /* Farbe nie allein (K-012 Regel 2): Symbol und Text. */
  .symbol {
    flex: none;
    display: flex;
    margin-top: calc((var(--typography-body-s-regular-line-height) - var(--size-icon-sm)) / 2);
  }
</style>
