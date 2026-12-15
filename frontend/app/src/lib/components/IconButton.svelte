<script lang="ts">
  import type { Snippet } from "svelte";

  type Props = {
    label: string;
    onclick: () => void;
    disabled?: boolean;
    children: Snippet;
  };

  let { label, onclick, disabled = false, children }: Props = $props();
</script>

<button type="button" class="icon-button" aria-label={label} {disabled} {onclick}>{@render children()}</button>

<style>
  .icon-button {
    flex: none;
    box-sizing: border-box;
    display: flex;
    align-items: center;
    justify-content: center;
    width: var(--size-control);
    height: var(--size-control);
    padding: 0;
    border: 0;
    border-radius: var(--radius-full);
    background: transparent;
    color: var(--text-secondary);
    cursor: pointer;
  }

  .icon-button:hover:not(:disabled) {
    background: var(--bg-muted);
    color: var(--text-primary);
  }

  .icon-button:disabled {
    background: var(--bg-muted);
    color: var(--text-muted);
    cursor: not-allowed;
  }

  .icon-button:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }

  @media (prefers-reduced-motion: no-preference) {
    .icon-button {
      transition: background-color var(--motion-duration-short) var(--motion-easing-standard);
    }
  }
</style>
