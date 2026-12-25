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
    /** Steht rechts in der Zeile von Hinweis und Fehlermeldung (Zähler, Wireframe S105) und hängt per aria-describedby am Steuerelement. */
    aside?: Snippet<[{ id: string }]>;
  };

  let { label, hint, error, disabled = false, control, aside }: Props = $props();

  const id = $props.id();
  const messageId = `${id}-message`;
  const asideId = `${id}-aside`;
  const hasMessage = $derived(!!(error || hint));
  const describedby = $derived([hasMessage ? messageId : undefined, aside ? asideId : undefined].filter(Boolean).join(" ") || undefined);
</script>

<div class="field" class:disabled>
  <label for={id}>{label}</label>
  {@render control({ id, describedby, invalid: !!error })}
  {#if aside}
    <div class="footer">
      {#if hasMessage}
        <div class="message"><FieldMessage id={messageId} {hint} {error} /></div>
      {/if}
      <div class="aside">{@render aside({ id: asideId })}</div>
    </div>
  {:else if hasMessage}
    <FieldMessage id={messageId} {hint} {error} />
  {/if}
</div>

<style>
  .field {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    max-width: calc(var(--size-text-max) / 2);
  }

  .footer {
    display: flex;
    align-items: flex-start;
    gap: var(--space-3);
  }

  .message {
    flex: 1 1 0;
    min-width: 0;
  }

  .aside {
    flex: none;
    margin-left: auto;
  }

  label {
    color: var(--text-primary);
    font-family: var(--typography-nav-font-family), sans-serif;
    font-size: var(--typography-body-m-semibold-font-size);
    line-height: var(--typography-body-m-semibold-line-height);
    font-weight: var(--typography-weight-bold);
  }

  .disabled label {
    color: var(--text-muted);
  }

  /* Das Steuerelement kommt aus einem Snippet der Eltern-Komponente und trägt deshalb nicht die Svelte-Klasse dieser Datei. */
  .field :global(.control) {
    box-sizing: border-box;
    width: 100%;
    min-height: var(--size-control);
    padding: 0 var(--space-4);
    border: 1.5px solid var(--border-control);
    border-radius: var(--radius-lg);
    background: var(--bg-surface);
    color: var(--text-primary);
    font-family: inherit;
    font-size: var(--typography-body-m-regular-font-size);
    line-height: var(--typography-body-m-regular-line-height);
  }

  .field :global(textarea.control) {
    padding: var(--space-2) var(--space-4);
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
    background: var(--bg-muted);
    color: var(--text-muted);
    cursor: not-allowed;
  }
</style>
