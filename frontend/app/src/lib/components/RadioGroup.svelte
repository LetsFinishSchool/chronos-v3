<script lang="ts">
  import FieldMessage from "./FieldMessage.svelte";

  // `description` steht unter der Beschriftung und beschreibt die Option für Hilfstechnik.
  type Option = { value: string; label: string; description?: string; disabled?: boolean };

  type Props = {
    label: string;
    options: readonly Option[];
    value?: string;
    name?: string;
    hint?: string;
    error?: string;
    required?: boolean;
    disabled?: boolean;
  };

  let { label, options, value = $bindable(), name, hint, error, required = false, disabled = false }: Props = $props();

  const id = $props.id();
  const messageId = `${id}-message`;
  const hasMessage = $derived(!!(error || hint));
</script>

<!-- aria-invalid ist weder an fieldset (Rolle group) noch an input type="radio" erlaubt; der Fehler erreicht Screenreader über die Beschreibung der Gruppe. -->
<fieldset {disabled} class:invalid={!!error} aria-describedby={hasMessage ? messageId : undefined}>
  <legend>{label}</legend>
  {#each options as option, index}
    <div class="row">
      <input
        id="{id}-{index}"
        type="radio"
        name={name ?? id}
        value={option.value}
        bind:group={value}
        {required}
        disabled={option.disabled}
        aria-describedby={option.description ? `${id}-${index}-description` : undefined}
      />
      <div class="text">
        <label for="{id}-{index}">{option.label}</label>
        {#if option.description}<span class="description" id="{id}-{index}-description">{option.description}</span>{/if}
      </div>
    </div>
  {/each}
  {#if hasMessage}
    <FieldMessage id={messageId} {hint} {error} />
  {/if}
</fieldset>

<style>
  fieldset {
    min-width: 0;
    max-width: calc(var(--size-text-max) / 2);
    margin: 0;
    padding: 0;
    border: 0;
  }

  legend {
    margin-bottom: var(--space-1);
    padding: 0;
    color: var(--text-primary);
    font-size: var(--typography-body-s-semibold-font-size);
    line-height: var(--typography-body-s-semibold-line-height);
    font-weight: var(--typography-body-s-semibold-font-weight);
  }

  fieldset:disabled legend {
    color: var(--text-muted);
  }

  .row {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
  }

  .row + .row {
    margin-top: var(--space-2);
  }

  .text {
    display: flex;
    flex-direction: column;
  }

  .description {
    color: var(--text-secondary);
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
  }

  fieldset:disabled .description {
    color: var(--text-muted);
  }

  label {
    padding-top: calc((var(--space-6) - var(--typography-body-m-regular-line-height)) / 2);
    color: var(--text-primary);
    font-size: var(--typography-body-m-regular-font-size);
    line-height: var(--typography-body-m-regular-line-height);
  }

  input:disabled + .text label {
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
    border-radius: var(--radius-full);
    background: var(--bg-surface);
    cursor: pointer;
  }

  input:checked::before {
    content: "";
    width: var(--space-3);
    height: var(--space-3);
    border-radius: var(--radius-full);
    background: var(--brand-primary);
  }

  input:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }

  .invalid input {
    border-color: var(--border-danger);
    box-shadow: inset 0 0 0 1px var(--border-danger);
  }

  input:disabled {
    border-color: var(--border-default);
    background: var(--bg-muted);
    cursor: not-allowed;
  }

  input:disabled:checked::before {
    background: var(--text-muted);
  }
</style>
