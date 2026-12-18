<script lang="ts">
  import { Calendar, CalendarPlus, ChevronLeft, ChevronRight, RefreshCw } from "@lucide/svelte";
  import { onMount, tick } from "svelte";
  import Alert from "#lib/components/Alert.svelte";
  import Button from "#lib/components/Button.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import { t } from "#lib/i18n";
  import { listTeams } from "#lib/teams/api";
  import { listAppointments, type Appointment, type AppointmentDetail } from "./api";
  import AppointmentCreateDialog from "./AppointmentCreateDialog.svelte";
  import { takeFlash } from "./flash";
  import { groupAppointments, type Group } from "./format";
  import AppointmentRow from "./AppointmentRow.svelte";
  import NextCard from "./NextCard.svelte";
  import ZoneNotice from "./ZoneNotice.svelte";

  // `past`: die Unterseite „Vergangene Termine“, sonst die Liste der kommenden.
  let { past = false }: { past?: boolean } = $props();

  type View =
    | { kind: "loading" }
    | { kind: "error" }
    // `member`: Die Person ist in mindestens einem Team; ohne Team gibt es keinen Ort für Termine und keine vergangenen.
    | { kind: "ready"; next?: Appointment; groups: Group<Appointment>[]; truncated: boolean; empty: boolean; member: boolean };

  let view = $state<View>({ kind: "loading" });
  let heading = $state<HTMLElement>();
  let alert = $state<HTMLElement>();
  let latest = 0;

  let createOpen = $state(false);
  let notice = $state<string>();
  let noticeRef = $state<HTMLElement>();
  let createTrigger: Element | null = null;
  let createdId: string | undefined;
  let createdTitle = "";

  // `silent`: Nach dem Anlegen bleibt die Liste stehen, bis die neue da ist.
  async function load(options: { silent?: boolean } = {}) {
    const mine = ++latest;
    if (!options.silent) view = { kind: "loading" };
    let next: View;
    try {
      const { appointments, truncated } = await listAppointments(past);
      // Die Teamliste entscheidet nur, welche der beiden Leervarianten gilt; sonst braucht die Seite sie nicht.
      const member = past || appointments.length > 0 || (await listTeams()).some((team) => team.member);
      // „Als Nächstes“ zeigt den ersten Termin, der nicht abgesagt ist, und steht nicht noch einmal in der Liste darunter.
      const first = past ? undefined : appointments.find((appointment) => appointment.status !== "cancelled");
      const rest = first ? appointments.filter((appointment) => appointment !== first) : appointments;
      next = { kind: "ready", next: first, groups: groupAppointments(rest, !past), truncated, empty: appointments.length === 0, member };
    } catch {
      next = { kind: "error" };
    }
    if (mine === latest) view = next;
  }

  // „Erneut versuchen“ verschwindet mit dem Neuladen; ohne Ziel fiele der Fokus auf body.
  async function retry() {
    await load();
    await tick();
    (heading ?? alert)?.focus();
  }

  // `currentTarget` statt `activeElement`: Safari fokussiert Buttons beim Klick nicht.
  function openCreate(event: MouseEvent) {
    createTrigger = event.currentTarget as Element;
    createdId = undefined;
    notice = undefined;
    createOpen = true;
  }

  // Der Dialog bleibt bis zum Neuladen im Ladezustand, damit `closed` den neuen Eintrag schon findet.
  async function created(appointment: AppointmentDetail) {
    createdId = appointment.id;
    createdTitle = appointment.title;
    await load({ silent: true });
    await tick();
  }

  // Der neue Eintrag bekommt den Fokus; steht er nicht in der Liste (zu weit hinten oder gekürzt), bleibt der Auslöser das Ziel.
  function closed() {
    // Erst jetzt einfügen: Während der Dialog offen ist, ist die Seite dahinter inert, und Hilfstechnik sagt eine dann eingefügte Statusregion nicht an.
    if (createdId) notice = t("appointments-created", { title: createdTitle });
    const entry = createdId ? document.querySelector<HTMLElement>(`main a[href="/termine/${createdId}"]`) : null;
    const target = entry ?? createTrigger;
    if (target?.isConnected) (target as HTMLElement).focus();
    else heading?.focus();
    createdId = undefined;
  }

  // Eine Meldung der vorigen Seite (Termin gelöscht) bekommt nach dem Laden den Fokus; vorher gäbe es sie noch nicht.
  onMount(() => {
    notice = takeFlash();
    void load().then(async () => {
      if (!notice) return;
      await tick();
      noticeRef?.focus();
    });
  });
</script>

<svelte:head>
  <title>{past ? t("appointments-past-title") : t("appointments-title")}</title>
</svelte:head>

<main>
  {#if past}
    <a class="back" href="/termine"><Icon icon={ChevronLeft} size="sm" />{t("appointments-back")}</a>
  {/if}
  <div class="head">
    <h1 tabindex="-1" bind:this={heading}>{past ? t("appointments-past-title") : t("appointments-title")}</h1>
    <!-- Ohne Team gibt es keinen Ort für einen Termin; bis die Mitgliedschaft bekannt ist, bleibt der Button zu. -->
    {#if !past && (view.kind === "loading" || (view.kind === "ready" && view.member))}
      <Button disabled={view.kind === "loading"} onclick={openCreate}>
        <span class="create"><Icon icon={CalendarPlus} /><span class="label">{t("appointments-create")}</span></span>
      </Button>
    {/if}
  </div>

  {#if notice && view.kind !== "loading"}
    <div class="notice"><Alert variant="success" bind:ref={noticeRef} onclose={() => (notice = undefined)}>{notice}</Alert></div>
  {/if}

  {#if view.kind === "error"}
    <div class="stack">
      <Alert variant="danger" bind:ref={alert}>{t("appointments-error")}</Alert>
      <div>
        <Button variant="secondary" onclick={retry}><Icon icon={RefreshCw} />{t("appointments-retry")}</Button>
      </div>
    </div>
  {:else if view.kind === "loading"}
    {#if !past}
      <section aria-labelledby="appointments-next">
        <h2 class="eyebrow" id="appointments-next">{t("home-next")}</h2>
      </section>
    {/if}
    <div role="status" class="loading">{t("list-loading")}</div>
    <ul class="skeleton" aria-hidden="true">
      {#each [0, 1, 2] as row (row)}
        <li><span class="tile"></span><span class="bars"><span></span><span></span></span></li>
      {/each}
    </ul>
  {:else if past}
    {#if view.empty}
      <p class="empty">{t("appointments-past-empty")}</p>
    {:else}
      <ZoneNotice />
      {@render groups(view.groups, "h2")}
      {#if view.truncated}<Alert variant="info">{t("appointments-truncated-past")}</Alert>{/if}
    {/if}
  {:else if !view.member}
    <div class="empty">
      <p>{t("appointments-empty-no-team")}</p>
      <Button variant="secondary" href="/teams">{t("appointments-empty-teams")}</Button>
    </div>
  {:else}
    {#if !view.empty}<ZoneNotice />{/if}
    <section class="next" aria-labelledby="appointments-next">
      <h2 class="eyebrow" id="appointments-next">{t("home-next")}</h2>
      {#if view.next}
        <NextCard appointment={view.next} />
      {:else}
        <div class="next-empty">
          <span class="next-icon" aria-hidden="true"><Icon icon={Calendar} size="lg" /></span>
          <div>
            <p class="next-title">{t("home-next-empty-title")}</p>
            <p class="next-text">{t("home-next-empty-text")}</p>
          </div>
        </div>
      {/if}
    </section>

    {#if view.empty}
      <a class="more" href="/termine/vergangen">{t("appointments-past-link-long")}<Icon icon={ChevronRight} size="sm" /></a>
    {:else}
      <section aria-labelledby="appointments-upcoming">
        <div class="section-head">
          <h2 id="appointments-upcoming">{t("appointments-upcoming")}</h2>
          <a class="more" href="/termine/vergangen">{t("appointments-past-link")}<Icon icon={ChevronRight} size="sm" /></a>
        </div>
        {#if view.groups.length === 0}
          <p class="none">{t("appointments-upcoming-none")}</p>
        {:else}
          {@render groups(view.groups, "h3")}
        {/if}
        {#if view.truncated}<Alert variant="info">{t("appointments-truncated-upcoming")}</Alert>{/if}
      </section>
    {/if}
  {/if}
</main>

<AppointmentCreateDialog bind:open={createOpen} oncreated={created} onclose={closed} />

{#snippet groups(list: Group<Appointment>[], level: "h2" | "h3")}
  {#each list as group (group.key)}
    <section class="group" aria-labelledby="group-{group.key}">
      <svelte:element this={level} class="group-title" id="group-{group.key}">{group.label}</svelte:element>
      <ul class="rows">
        {#each group.items as appointment (appointment.id)}
          <li><AppointmentRow {appointment} /></li>
        {/each}
      </ul>
    </section>
  {/each}
{/snippet}

<style>
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    margin-bottom: var(--space-4);
  }

  .head h1 {
    margin: 0;
  }

  .create {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
  }

  .label {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  /* Wie auf der Teamliste: mobil ein runder Knopf nur mit Symbol, der Text bleibt als Name erhalten (QA-005). */
  @media not (min-width: 768px) {
    .head :global(.button) {
      width: var(--size-control);
      padding: 0;
    }
  }

  /* 768 px ist breakpoint.tablet; Variablen gelten in Media Queries nicht. */
  @media (min-width: 768px) {
    .label {
      position: static;
      width: auto;
      height: auto;
      overflow: visible;
      clip-path: none;
      white-space: normal;
    }
  }

  .notice {
    margin-bottom: var(--space-6);
  }

  h1:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
    border-radius: var(--radius-md);
  }

  h2 {
    margin: 0;
    font-family: var(--typography-heading-h2-font-family), sans-serif;
    font-size: var(--typography-heading-h3-font-size);
    line-height: var(--typography-heading-h3-line-height);
    font-weight: var(--typography-heading-h3-font-weight);
  }

  .back,
  .more {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    min-height: var(--space-6);
    font-family: var(--typography-nav-font-family), sans-serif;
    font-weight: var(--typography-weight-bold);
    text-decoration: none;
    white-space: nowrap;
  }

  .back {
    margin-bottom: var(--space-2);
  }

  .back:hover,
  .more:hover {
    text-decoration: underline;
  }

  .next {
    margin-bottom: var(--space-8);
  }

  h2.eyebrow {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin-bottom: var(--space-3);
    color: var(--text-secondary);
    font-family: var(--typography-nav-font-family), sans-serif;
    font-size: var(--typography-body-s-semibold-font-size);
    line-height: var(--typography-body-s-semibold-line-height);
    font-weight: var(--typography-weight-extrabold);
  }

  .eyebrow::before {
    content: "";
    width: var(--space-2);
    height: var(--space-2);
    border-radius: 50%;
    background: var(--bg-accent);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--bg-accent) 40%, transparent);
  }

  .next-empty {
    display: flex;
    align-items: flex-start;
    gap: var(--space-4);
    padding: var(--space-6);
    border: 1px solid var(--border-default);
    border-radius: var(--radius-2xl);
    background: var(--bg-surface);
    box-shadow: var(--shadow-glow);
  }

  .next-icon {
    display: grid;
    place-items: center;
    flex: none;
    width: var(--space-12);
    height: var(--space-12);
    border-radius: var(--radius-xl);
    background: var(--bg-accent);
    color: var(--text-on-accent);
  }

  .next-empty p {
    margin: 0;
  }

  .next-title {
    color: var(--text-primary);
    font-family: var(--typography-heading-h3-font-family), sans-serif;
    font-size: var(--typography-heading-h3-font-size);
    line-height: var(--typography-heading-h3-line-height);
    font-weight: var(--typography-heading-h3-font-weight);
  }

  .next-text {
    margin-top: var(--space-1);
  }

  .section-head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--space-3);
    margin-bottom: var(--space-4);
  }

  .group {
    margin-bottom: var(--space-6);
  }

  .group-title {
    margin: 0 0 var(--space-2);
    color: var(--text-secondary);
    font-family: var(--typography-nav-compact-font-family), sans-serif;
    font-size: var(--typography-nav-compact-font-size);
    line-height: var(--typography-nav-compact-line-height);
    font-weight: var(--typography-weight-extrabold);
    letter-spacing: var(--typography-tracking-caps);
    text-transform: uppercase;
  }

  .rows,
  .skeleton {
    margin: 0;
    padding: 0;
    list-style: none;
    background: var(--bg-surface);
    border: 1px solid var(--border-default);
    border-radius: var(--radius-xl);
    overflow: hidden;
  }

  .rows li + li,
  .skeleton li + li {
    border-top: 1px solid var(--border-default);
  }

  .skeleton li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-4);
  }

  .tile {
    flex: none;
    width: var(--size-date-tile);
    height: var(--size-date-tile);
    border-radius: var(--radius-lg);
    background: var(--bg-muted);
  }

  .bars {
    display: grid;
    gap: var(--space-2);
    flex: 1;
  }

  .bars span {
    height: var(--space-3);
    border-radius: var(--radius-md);
    background: var(--bg-muted);
  }

  .bars span:first-child {
    width: 60%;
  }

  .loading {
    margin-bottom: var(--space-3);
    color: var(--text-muted);
    font-size: var(--typography-body-s-regular-font-size);
  }

  .none {
    color: var(--text-muted);
  }

  .empty {
    box-sizing: border-box;
    max-width: var(--size-text-max);
    padding: var(--space-4);
    background: var(--bg-surface);
    border: 1px solid var(--border-default);
    border-radius: var(--radius-lg);
  }

  .empty p {
    margin: 0 0 var(--space-4);
    color: var(--text-muted);
  }

  p.empty {
    margin: 0;
  }

  .stack {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }
</style>
