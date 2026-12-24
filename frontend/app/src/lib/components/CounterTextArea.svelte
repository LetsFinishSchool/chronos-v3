<script lang="ts">
  import { untrack } from "svelte";
  import type { HTMLTextareaAttributes } from "svelte/elements";
  import { t } from "#lib/i18n";
  import { counterLevel, countChars } from "./counter";
  import Field from "./Field.svelte";

  type Props = Omit<HTMLTextareaAttributes, "id" | "class" | "value" | "disabled" | "children" | "maxlength" | "aria-describedby" | "aria-invalid"> & {
    label: string;
    /** Höchstzahl der Zeichen. Das Feld kürzt nicht (kein maxlength): Der Zähler zeigt das Übermaß, die Prüfung beim Absenden sperrt es. */
    maxLength: number;
    value?: string;
    hint?: string;
    /** Ohne Angabe erscheint über dem Limit eine Standardmeldung. */
    error?: string;
    disabled?: boolean;
  };

  let { label, maxLength, value = $bindable(""), hint, error, disabled = false, ...rest }: Props = $props();

  const count = $derived(countChars(value));
  const level = $derived(counterLevel(count, maxLength));
  const shownError = $derived(error ?? (level === "over" ? t("counter-over-limit", { max: maxLength }) : undefined));

  // Die Live-Region ändert sich nur beim Wechsel der Stufe, nicht bei jedem Anschlag.
  let announcement = $state("");
  $effect(() => {
    const current = level;
    untrack(() => {
      announcement =
        current === "over"
          ? t("counter-excess", { excess: count - maxLength })
          : current === "warn"
            ? t("counter-remaining", { remaining: maxLength - count })
            : "";
    });
  });
</script>

<Field {label} {hint} error={shownError} {disabled}>
  {#snippet control({ id, describedby, invalid })}
    <textarea {...rest} {id} {disabled} class="control" bind:value aria-describedby={describedby} aria-invalid={invalid ? "true" : undefined}></textarea>
  {/snippet}
  {#snippet aside({ id })}
    <span {id} class="counter {disabled ? 'disabled' : level}">{count} / {maxLength}</span>
    <span class="visually-hidden" aria-live="polite">{announcement}</span>
  {/snippet}
</Field>

<style>
  textarea {
    min-height: calc(var(--space-20) + 2 * var(--space-2));
    resize: vertical;
  }

  .counter {
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
    white-space: nowrap;
  }

  .normal {
    color: var(--text-secondary);
  }

  .warn {
    color: var(--text-warning);
  }

  .over {
    color: var(--text-danger);
    font-weight: var(--typography-weight-semibold);
  }

  .disabled {
    color: var(--text-muted);
  }

  .visually-hidden {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
</style>
