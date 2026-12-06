<script lang="ts">
  import type { HTMLSelectAttributes } from "svelte/elements";
  import Field from "./Field.svelte";

  type Option = { value: string; label: string; disabled?: boolean };

  type Props = Omit<HTMLSelectAttributes, "id" | "class" | "value" | "disabled" | "children" | "multiple" | "aria-describedby" | "aria-invalid"> & {
    label: string;
    options: readonly Option[];
    value?: string;
    placeholder?: string;
    hint?: string;
    error?: string;
    disabled?: boolean;
  };

  let { label, options, value = $bindable(""), placeholder, hint, error, disabled = false, ...rest }: Props = $props();
</script>

<Field {label} {hint} {error} {disabled}>
  {#snippet control({ id, describedby, invalid })}
    <select {...rest} {id} {disabled} class="control" bind:value aria-describedby={describedby} aria-invalid={invalid ? "true" : undefined}>
      {#if placeholder}
        <option value="">{placeholder}</option>
      {/if}
      {#each options as option}
        <option value={option.value} disabled={option.disabled}>{option.label}</option>
      {/each}
    </select>
  {/snippet}
</Field>

<style>
  select {
    min-height: var(--space-10);
  }
</style>
