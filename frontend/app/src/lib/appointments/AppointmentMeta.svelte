<script lang="ts">
  import { Clock, MapPin } from "@lucide/svelte";
  import Icon from "#lib/components/Icon.svelte";
  import type { Appointment } from "./api";
  import { dateText, timeText } from "./format";

  // Zeile mit Zeit und, falls vorhanden, Ort. Das Datum steht nur für Hilfstechnik im Text, sehen lässt es die Kachel.
  let { appointment }: { appointment: Appointment } = $props();
</script>

<span class="meta">
  <Icon icon={Clock} size="sm" />
  <span><span class="sr-only">{dateText(appointment)}, </span>{timeText(appointment)}</span>
</span>
{#if appointment.location}
  <span class="meta"><Icon icon={MapPin} size="sm" /><span>{appointment.location}</span></span>
{/if}

<style>
  .meta {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    color: var(--text-secondary);
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
  }

  .meta > span {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .sr-only {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
</style>
