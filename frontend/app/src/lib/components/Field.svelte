<script lang="ts">
  import type { Snippet } from "svelte";
  import FieldMessage from "./FieldMessage.svelte";

  type ControlProps = { id: string; describedby: string | undefined; invalid: boolean };

  type Props = {
    label: string;
    hint?: string;
    error?: string;
    disabled?: boolean;
    control: Snippet<[ControlProps]>;
  };

  let { label, hint, error, disabled = false, control }: Props = $props();

  const id = $props.id();
  const messageId = `${id}-message`;
  const hasMessage = $derived(!!(error || hint));
</script>

<div class="field" class:disabled>
  <label for={id}>{label}</label>
  {@render control({ id, describedby: hasMessage ? messageId : undefined, invalid: !!error })}
  {#if hasMessage}
    <FieldMessage id={messageId} {hint} {error} />
  {/if}
</div>

<style>
  .field {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    max-width: calc(var(--size-text-max) / 2);
  }

  label {
    color: var(--text-primary);
    font-size: var(--typography-body-s-semibold-font-size);
    line-height: var(--typography-body-s-semibold-line-height);
    font-weight: var(--typography-body-s-semibold-font-weight);
  }

  .disabled label {
    color: var(--text-muted);
  }

  /* Das Steuerelement kommt aus einem Snippet der Eltern-Komponente und trägt deshalb nicht die Svelte-Klasse dieser Datei. */
  .field :global(.control) {
    box-sizing: border-box;
    width: 100%;
    padding: var(--space-2) var(--space-3);
    border: 1px solid var(--border-control);
    border-radius: var(--radius-md);
    background: var(--bg-muted);
    color: var(--text-primary);
    font-family: inherit;
    font-size: var(--typography-body-m-regular-font-size);
    line-height: var(--typography-body-m-regular-line-height);
  }

  .field :global(.control:focus-visible) {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }

  .field :global(.control[aria-invalid="true"]) {
    border-color: var(--border-danger);
    box-shadow: inset 0 0 0 1px var(--border-danger);
  }

  .field :global(.control:disabled) {
    border-color: var(--border-default);
    color: var(--text-muted);
    cursor: not-allowed;
  }
</style>
