<script lang="ts">
  import type { HTMLInputAttributes } from "svelte/elements";
  import FieldMessage from "./FieldMessage.svelte";

  type Props = Omit<HTMLInputAttributes, "id" | "class" | "type" | "checked" | "value" | "disabled" | "children" | "aria-describedby" | "aria-invalid"> & {
    label: string;
    checked?: boolean;
    hint?: string;
    error?: string;
    /** Fehlerrahmen ohne Meldungstext, wenn die Meldung an anderer Stelle steht. */
    invalid?: boolean;
    disabled?: boolean;
  };

  let { label, checked = $bindable(false), hint, error, invalid = false, disabled = false, ...rest }: Props = $props();

  const id = $props.id();
  const messageId = `${id}-message`;
  const hasMessage = $derived(!!(error || hint));
</script>

<div class="choice" class:disabled>
  <div class="row">
    <input {...rest} {id} {disabled} type="checkbox" bind:checked aria-describedby={hasMessage ? messageId : undefined} aria-invalid={error || invalid ? "true" : undefined} />
    <label for={id}>{label}</label>
  </div>
  {#if hasMessage}
    <FieldMessage id={messageId} {hint} {error} />
  {/if}
</div>

<style>
  .choice {
    max-width: calc(var(--size-text-max) / 2);
  }

  .row {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
  }

  label {
    padding-top: calc((var(--space-6) - var(--typography-body-m-regular-line-height)) / 2);
    color: var(--text-primary);
    font-size: var(--typography-body-m-regular-font-size);
    line-height: var(--typography-body-m-regular-line-height);
  }

  .disabled label {
    color: var(--text-muted);
  }

  input {
    appearance: none;
    flex: none;
    box-sizing: border-box;
    display: grid;
    place-content: center;
    width: var(--space-6);
    height: var(--space-6);
    margin: 0;
    border: 1px solid var(--border-control);
    border-radius: calc(var(--radius-md) / 2);
    background: var(--bg-surface);
    cursor: pointer;
  }

  input:checked {
    border-color: var(--brand-primary);
    background: var(--brand-primary);
  }

  /* Haken aus Rahmenlinien, damit kein Bild mit fester Farbe nötig ist. */
  input:checked::before {
    content: "";
    width: var(--space-2);
    height: var(--space-3);
    margin-top: -2px;
    border: solid var(--text-on-brand);
    border-width: 0 2px 2px 0;
    transform: rotate(45deg);
  }

  input:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }

  input[aria-invalid="true"] {
    border-color: var(--border-danger);
    box-shadow: inset 0 0 0 1px var(--border-danger);
  }

  input:disabled {
    border-color: var(--border-default);
    background: var(--bg-muted);
    cursor: not-allowed;
  }

  input:disabled:checked::before {
    border-color: var(--text-muted);
  }
</style>
