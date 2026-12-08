<script lang="ts">
  import type { HTMLInputAttributes } from "svelte/elements";
  import Field from "./Field.svelte";

  type Props = Omit<HTMLInputAttributes, "id" | "class" | "value" | "type" | "disabled" | "children" | "aria-describedby" | "aria-invalid"> & {
    label: string;
    value?: string;
    type?: "text" | "email" | "tel" | "url" | "search" | "password";
    hint?: string;
    error?: string;
    disabled?: boolean;
  };

  let { label, value = $bindable(""), type = "text", hint, error, disabled = false, ...rest }: Props = $props();
</script>

<Field {label} {hint} {error} {disabled}>
  {#snippet control({ id, describedby, invalid })}
    <input {...rest} {id} {type} {disabled} class="control" bind:value aria-describedby={describedby} aria-invalid={invalid ? "true" : undefined} />
  {/snippet}
</Field>

<style>
  input {
    min-height: var(--space-10);
  }
</style>
