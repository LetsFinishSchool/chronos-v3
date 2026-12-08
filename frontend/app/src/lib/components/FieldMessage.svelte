<script lang="ts">
  type Props = {
    id: string;
    hint?: string;
    error?: string;
  };

  let { id, hint, error }: Props = $props();
</script>

<p {id} class="message" class:error={!!error}>
  {#if error}
    <span class="symbol" aria-hidden="true">!</span>
  {/if}
  <span>{error || hint}</span>
</p>

<style>
  .message {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
    margin: var(--space-1) 0 0;
    color: var(--text-secondary);
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
  }

  .error {
    color: var(--text-danger);
  }

  /* Farbe nie allein (K-012 Regel 2): Symbol und Text. */
  .symbol {
    flex: none;
    box-sizing: border-box;
    width: var(--space-4);
    height: var(--space-4);
    margin-top: calc((var(--typography-body-s-regular-line-height) - var(--space-4)) / 2);
    border: 2px solid var(--text-danger);
    border-radius: var(--radius-full);
    font-size: var(--typography-caption-font-size);
    line-height: calc(var(--space-4) - 4px);
    font-weight: var(--typography-body-s-semibold-font-weight);
    text-align: center;
  }
</style>
