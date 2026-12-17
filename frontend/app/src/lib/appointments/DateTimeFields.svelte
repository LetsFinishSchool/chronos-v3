<script lang="ts">
  import Field from "#lib/components/Field.svelte";
  import FieldMessage from "#lib/components/FieldMessage.svelte";
  import { t } from "#lib/i18n";

  type Props = {
    legend: string;
    date: string;
    time: string;
    /** Eine Meldung für die Gruppe; beide Felder tragen den Fehlerrahmen (je Feld wäre sie auf 320 px zu schmal). */
    error?: string;
    disabled?: boolean;
    /** Kennung des Datumsfeldes für den Fokus auf das erste Feld mit Fehler. */
    field: string;
    /** Meldet, welcher Teil sich geändert hat. */
    oninput?: (part: "date" | "time", value: string) => void;
  };

  let { legend, date = $bindable(), time = $bindable(), error, disabled = false, field, oninput }: Props = $props();

  const id = $props.id();
  const messageId = `${id}-message`;
</script>

<fieldset {disabled} aria-describedby={error ? messageId : undefined}>
  <legend>{legend}</legend>
  <div class="pair">
    <Field label={t("appointment-date-label")} {disabled}>
      {#snippet control({ id: controlId })}
        <input
          id={controlId}
          type="date"
          class="control"
          data-field={field}
          bind:value={date}
          oninput={(event) => oninput?.("date", event.currentTarget.value)}
          aria-invalid={error ? "true" : undefined}
          {disabled}
        />
      {/snippet}
    </Field>
    <Field label={t("appointment-time-label")} {disabled}>
      {#snippet control({ id: controlId })}
        <input id={controlId} type="time" class="control" bind:value={time} oninput={(event) => oninput?.("time", event.currentTarget.value)} aria-invalid={error ? "true" : undefined} {disabled} />
      {/snippet}
    </Field>
  </div>
  {#if error}<FieldMessage id={messageId} {error} />{/if}
</fieldset>

<style>
  fieldset {
    min-width: 0;
    margin: 0;
    padding: 0;
    border: 0;
  }

  legend {
    margin-bottom: var(--space-2);
    padding: 0;
    color: var(--text-primary);
    font-family: var(--typography-nav-font-family), sans-serif;
    font-size: var(--typography-body-m-semibold-font-size);
    line-height: var(--typography-body-m-semibold-line-height);
    font-weight: var(--typography-weight-bold);
  }

  fieldset:disabled legend {
    color: var(--text-muted);
  }

  .pair {
    display: grid;
    grid-template-columns: minmax(0, 3fr) minmax(0, 2fr);
    gap: var(--space-3);
    margin-bottom: var(--space-2);
  }

  .pair :global(.field) {
    max-width: none;
  }

  .pair :global(.control) {
    padding-inline: var(--space-3);
  }
</style>
