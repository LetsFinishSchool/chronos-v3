<script lang="ts">
  import type { HTMLTextareaAttributes } from "svelte/elements";
  import Field from "./Field.svelte";

  type Props = Omit<HTMLTextareaAttributes, "id" | "class" | "value" | "disabled" | "children" | "aria-describedby" | "aria-invalid"> & {
    label: string;
    value?: string;
    hint?: string;
    error?: string;
    disabled?: boolean;
  };

  let { label, value = $bindable(""), hint, error, disabled = false, ...rest }: Props = $props();
</script>

<Field {label} {hint} {error} {disabled}>
  {#snippet control({ id, describedby, invalid })}
    <textarea {...rest} {id} {disabled} class="control" bind:value aria-describedby={describedby} aria-invalid={invalid ? "true" : undefined}></textarea>
  {/snippet}
</Field>

<style>
  textarea {
    min-height: calc(var(--space-20) + 2 * var(--space-2));
    resize: vertical;
  }
</style>
