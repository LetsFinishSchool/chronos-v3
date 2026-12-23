<script lang="ts">
  import type { ResponseStatus } from "@chronos/api";
  import DateTile from "#lib/components/DateTile.svelte";
  import type { Appointment } from "./api";
  import AppointmentMeta from "./AppointmentMeta.svelte";
  import { viewZone } from "./format";
  import ResponseBlock from "./ResponseBlock.svelte";

  let { appointment }: { appointment: Appointment } = $props();

  // Die Antwort gilt lokal, ohne die Liste neu zu laden. Sie gehört zum Termin: Die Karte wird beim stillen Neuladen
  // (neuer, früherer Termin) nicht neu gemountet und darf die Antwort des alten nicht übernehmen.
  let saved = $state<{ id: string; status: ResponseStatus }>();
  const response = $derived(saved?.id === appointment.id ? saved.status : appointment.my_response);
</script>

<!-- Der Link liegt auf dem Titel und ist per ::after auf die ganze Karte gestreckt; ein Link darf keine Buttons enthalten. -->
<article class="card">
  <div class="top">
    <DateTile at={new Date(appointment.starts_at)} timeZone={viewZone(appointment)} size="large" />
    <div class="body">
      <a class="title" href="/termine/{appointment.id}">{appointment.title}</a>
      <AppointmentMeta {appointment} />
      <span class="team">{appointment.team_name}</span>
    </div>
  </div>
  <div class="answer">
    <ResponseBlock appointment={{ ...appointment, my_response: response }} compact onsaved={(status) => (saved = { id: appointment.id, status })} onstale={() => {}} />
  </div>
</article>

<style>
  .card {
    position: relative;
    box-sizing: border-box;
    padding: var(--space-5);
    border: 1px solid var(--border-default);
    border-radius: var(--radius-2xl);
    background: var(--bg-surface);
    box-shadow: var(--shadow-glow);
  }

  .card:hover {
    border-color: var(--border-brand);
  }

  .top {
    display: flex;
    align-items: center;
    gap: var(--space-4);
  }

  .answer {
    margin-top: var(--space-4);
  }

  /* Nur die Buttons liegen über dem gestreckten Link; die freie Fläche des Blocks öffnet weiter das Detail. */
  .answer :global(.button) {
    position: relative;
    z-index: 1;
  }

  .body {
    display: grid;
    gap: calc(var(--space-1) / 2);
    min-width: 0;
  }

  .title {
    color: var(--text-primary);
    text-decoration: none;
    font-family: var(--typography-heading-h3-font-family), sans-serif;
    font-size: var(--typography-heading-h3-font-size);
    line-height: var(--typography-heading-h3-line-height);
    font-weight: var(--typography-heading-h3-font-weight);
    overflow-wrap: anywhere;
  }

  .title::after {
    content: "";
    position: absolute;
    inset: 0;
    border-radius: var(--radius-2xl);
  }

  .title:focus-visible {
    outline: none;
  }

  .title:focus-visible::after {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }

  .team {
    color: var(--text-secondary);
    font-size: var(--typography-caption-font-size);
    line-height: var(--typography-caption-line-height);
  }

</style>
