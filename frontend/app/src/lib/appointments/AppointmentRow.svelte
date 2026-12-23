<script lang="ts">
  import { Ban } from "@lucide/svelte";
  import Badge from "#lib/components/Badge.svelte";
  import DateTile from "#lib/components/DateTile.svelte";
  import { t } from "#lib/i18n";
  import type { Appointment } from "./api";
  import AppointmentMeta from "./AppointmentMeta.svelte";
  import { viewZone } from "./format";
  import { rowBadge } from "./response-state";

  let { appointment }: { appointment: Appointment } = $props();

  const cancelled = $derived(appointment.status === "cancelled");
  const answer = $derived(rowBadge(appointment, Date.now()));
</script>

<a class="row" href="/termine/{appointment.id}">
  <DateTile at={new Date(appointment.starts_at)} timeZone={viewZone(appointment)} />
  <span class="body">
    <span class="title" class:cancelled>{appointment.title}</span>
    <AppointmentMeta {appointment} />
    <span class="team">{appointment.team_name}</span>
  </span>
  {#if cancelled}
    <span class="status"><Badge icon={Ban}>{t("appointment-cancelled")}</Badge></span>
  {:else if answer}
    <span class="status"><Badge variant={answer.variant}>{t(answer.key)}</Badge></span>
  {/if}
</a>

<style>
  .row {
    box-sizing: border-box;
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-4);
    color: inherit;
    text-decoration: none;
  }

  .row:hover {
    background: var(--bg-muted);
  }

  .row:focus-visible {
    outline-offset: -2px;
    border-radius: var(--radius-xl);
  }

  .body {
    display: grid;
    gap: calc(var(--space-1) / 2);
    flex: 1;
    min-width: 0;
  }

  .title {
    color: var(--text-primary);
    font-family: var(--typography-body-m-semibold-font-family), sans-serif;
    font-size: var(--typography-body-m-semibold-font-size);
    line-height: var(--typography-body-m-semibold-line-height);
    font-weight: var(--typography-body-m-semibold-font-weight);
    overflow-wrap: anywhere;
  }

  .title.cancelled {
    color: var(--text-secondary);
    text-decoration: line-through;
  }

  .team {
    color: var(--text-secondary);
    font-size: var(--typography-caption-font-size);
    line-height: var(--typography-caption-line-height);
  }

  .status {
    flex: none;
    align-self: flex-end;
  }

  /* 768 px ist breakpoint.tablet; Variablen gelten in Media Queries nicht. */
  @media (max-width: 767px) {
    .row {
      align-items: flex-start;
      flex-wrap: wrap;
    }

    .status {
      flex-basis: 100%;
      padding-left: calc(var(--size-date-tile) + var(--space-3));
    }
  }

  @media (min-width: 768px) {
    .status {
      align-self: center;
    }
  }
</style>
