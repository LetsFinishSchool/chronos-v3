<script lang="ts">
  import DateTile from "#lib/components/DateTile.svelte";
  import type { Appointment } from "./api";
  import AppointmentMeta from "./AppointmentMeta.svelte";
  import { viewZone } from "./format";

  let { appointment }: { appointment: Appointment } = $props();
</script>

<a class="card" href="/termine/{appointment.id}">
  <DateTile at={new Date(appointment.starts_at)} timeZone={viewZone(appointment)} size="large" />
  <span class="body">
    <span class="title">{appointment.title}</span>
    <AppointmentMeta {appointment} />
    <span class="team">{appointment.team_name}</span>
  </span>
</a>

<style>
  .card {
    box-sizing: border-box;
    display: flex;
    align-items: center;
    gap: var(--space-4);
    padding: var(--space-5);
    border: 1px solid var(--border-default);
    border-radius: var(--radius-2xl);
    background: var(--bg-surface);
    box-shadow: var(--shadow-glow);
    color: inherit;
    text-decoration: none;
  }

  .card:hover {
    border-color: var(--border-brand);
  }

  .body {
    display: grid;
    gap: calc(var(--space-1) / 2);
    min-width: 0;
  }

  .title {
    color: var(--text-primary);
    font-family: var(--typography-heading-h3-font-family), sans-serif;
    font-size: var(--typography-heading-h3-font-size);
    line-height: var(--typography-heading-h3-line-height);
    font-weight: var(--typography-heading-h3-font-weight);
    overflow-wrap: anywhere;
  }

  .team {
    color: var(--text-secondary);
    font-size: var(--typography-caption-font-size);
    line-height: var(--typography-caption-line-height);
  }

</style>
