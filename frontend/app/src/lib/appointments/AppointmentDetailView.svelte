<script lang="ts">
  import type { ResponseStatus } from "@chronos/api";
  import { Calendar, ChevronLeft, Clock, MapPin, RefreshCw } from "@lucide/svelte";
  import { tick } from "svelte";
  import { goto } from "$app/navigation";
  import Alert from "#lib/components/Alert.svelte";
  import Button from "#lib/components/Button.svelte";
  import DateTile from "#lib/components/DateTile.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import { t } from "#lib/i18n";
  import { getAppointment, type AppointmentDetail } from "./api";
  import AppointmentActions from "./AppointmentActions.svelte";
  import AppointmentCancelDialog from "./AppointmentCancelDialog.svelte";
  import AppointmentDeleteDialog from "./AppointmentDeleteDialog.svelte";
  import AppointmentEditDialog from "./AppointmentEditDialog.svelte";
  import AppointmentReinstateDialog from "./AppointmentReinstateDialog.svelte";
  import { flash } from "./flash";
  import MessageSection from "#lib/messages/MessageSection.svelte";
  import { dateText, timeLines, viewZone } from "./format";
  import ResponseBlock from "./ResponseBlock.svelte";
  import ResponseSummary from "./ResponseSummary.svelte";
  import ZoneNotice from "./ZoneNotice.svelte";

  let { id }: { id: string } = $props();

  type View = { kind: "loading" } | { kind: "error" } | { kind: "not-found" } | { kind: "ready"; appointment: AppointmentDetail };

  let view = $state<View>({ kind: "loading" });
  let heading = $state<HTMLElement>();
  let alert = $state<HTMLElement>();
  let latest = 0;
  let editOpen = $state(false);
  let cancelOpen = $state(false);
  let reinstateOpen = $state(false);
  let deleteOpen = $state(false);
  // „Stattdessen entfallen lassen“ wechselt von einem Dialog zum anderen; der Fokus gehört dann dem zweiten.
  let switching = false;
  let notice = $state<string>();
  let refreshSummary = $state(0);
  // Erst beim Schließen des Dialogs einfügen: Dahinter ist die Seite inert, und Hilfstechnik sagt eine dann eingefügte Statusregion nicht an.
  let pendingNotice: string | undefined;

  /** Liefert, ob diese Ladung noch die jüngste ist. `silent` lässt die Ansicht stehen (der Dialog davor behält so seinen Platz). */
  async function load(target: string, silent = false): Promise<boolean> {
    const mine = ++latest;
    if (!silent) view = { kind: "loading" };
    let next: View;
    try {
      const result = await getAppointment(target);
      next = result.kind === "found" ? { kind: "ready", appointment: result.appointment } : { kind: "not-found" };
    } catch {
      next = { kind: "error" };
    }
    if (mine !== latest) return false;
    if (silent && next.kind === "error") return true;
    view = next;
    return true;
  }

  // Die Antwort des Servers ist schon der neue Stand; ein Neuladen ließe die Aktionen und damit den Fokus verschwinden.
  function applied(appointment: AppointmentDetail, message: string) {
    latest += 1;
    view = { kind: "ready", appointment };
    pendingNotice = message;
  }

  // Die Antwort des Servers ist gespeichert; ein Neuladen ließe den Fokus vom Button verschwinden.
  function responded(status: ResponseStatus) {
    if (view.kind !== "ready") return;
    refreshSummary += 1;
    latest += 1;
    view = { kind: "ready", appointment: { ...view.appointment, my_response: status } };
  }

  // Abgesagt oder nicht mehr verfügbar, während der Dialog offen war: Die Seite dahinter zeigt den neuen Stand.
  function stale() {
    void load(id, true);
  }

  async function dialogClosed(focusSelector: string) {
    notice = pendingNotice;
    pendingNotice = undefined;
    await tick();
    (document.querySelector<HTMLElement>(focusSelector) ?? heading)?.focus();
  }

  // Der Router setzt den Fokus auf die Überschrift, sobald die Seite wechselt; zu dem Zeitpunkt lädt der Termin noch und es gibt keine.
  // Hat die Person inzwischen nichts anderes gewählt, geht der Fokus nach dem Laden dorthin.
  async function focusHeading(): Promise<void> {
    await tick();
    if (document.activeElement === document.body || document.activeElement === null) heading?.focus();
  }

  // „Erneut versuchen“ verschwindet mit dem Neuladen; ohne Ziel fiele der Fokus auf body.
  async function retry(): Promise<void> {
    await load(id);
    await tick();
    (heading ?? alert)?.focus();
  }

  $effect(() => {
    void load(id).then((current) => {
      if (current) void focusHeading();
    });
  });

  function whenText(appointment: AppointmentDetail): string {
    return t("appointment-delete-when", { date: dateText(appointment), time: timeLines(appointment, true).time });
  }

  // Der Termin ist weg: Die Liste meldet es, die Seite hier gäbe nur „nicht gefunden“ aus.
  async function deleted() {
    flash(t("appointment-deleted"));
    await goto("/termine");
  }

  const cancelled = $derived(view.kind === "ready" && view.appointment.status === "cancelled");
</script>

<svelte:head>
  <title>{view.kind === "ready" ? view.appointment.title : view.kind === "not-found" ? t("appointment-not-found-title") : t("appointments-title")}</title>
</svelte:head>

<main>
  <div class="top">
    <a class="back" href="/termine"><Icon icon={ChevronLeft} size="sm" />{t("appointments-back")}</a>
    {#if view.kind === "ready"}
      <AppointmentActions
        title={view.appointment.title}
        {cancelled}
        onedit={() => {
          notice = undefined;
          editOpen = true;
        }}
        oncancel={() => {
          notice = undefined;
          cancelOpen = true;
        }}
        onreinstate={() => {
          notice = undefined;
          reinstateOpen = true;
        }}
        ondelete={() => {
          notice = undefined;
          deleteOpen = true;
        }}
      />
    {/if}
  </div>

  {#if notice && view.kind === "ready"}
    <div class="notice"><Alert variant="success" onclose={() => (notice = undefined)}>{notice}</Alert></div>
  {/if}

  {#if view.kind === "loading"}
    <div role="status" class="loading">{t("list-loading")}</div>
    <div class="skeleton" aria-hidden="true">
      <span class="tile"></span>
      <span class="bars"><span></span><span></span></span>
    </div>
  {:else if view.kind === "error"}
    <div class="stack">
      <Alert variant="danger" bind:ref={alert}>{t("appointment-error")}</Alert>
      <div>
        <Button variant="secondary" onclick={retry}><Icon icon={RefreshCw} />{t("appointments-retry")}</Button>
      </div>
    </div>
  {:else if view.kind === "not-found"}
    <!-- Unbekannt, fremd und gelöscht sehen gleich aus und verraten nichts über die Existenz. -->
    <h1 tabindex="-1" bind:this={heading}>{t("appointment-not-found-title")}</h1>
    <p>{t("appointment-not-found-text")}</p>
  {:else}
    {@const appointment = view.appointment}
    {@const time = timeLines(appointment, true)}
    <header>
      <DateTile at={new Date(appointment.starts_at)} timeZone={viewZone(appointment)} size="large" />
      <div class="heading">
        <p class="team">{appointment.team_name}</p>
        <h1 tabindex="-1" bind:this={heading} class:cancelled>{appointment.title}</h1>
      </div>
    </header>

    {#if cancelled}
      <div class="notice"><Alert variant="warning">{t("appointment-cancelled-notice")}</Alert></div>
    {/if}
    <ZoneNotice />

    <section class="card">
      <dl>
        <div>
          <dt class="sr-only">{t("appointment-date")}</dt>
          <dd><Icon icon={Calendar} size="md" />{dateText(appointment)}</dd>
        </div>
        <div>
          <dt class="sr-only">{t("appointment-time")}</dt>
          <dd>
            <Icon icon={Clock} size="md" />
            <span>{time.time}{#if time.inAppointmentZone}<span class="zone">{time.inAppointmentZone}</span>{/if}</span>
          </dd>
        </div>
        {#if appointment.location}
          <div>
            <dt class="sr-only">{t("appointment-place")}</dt>
            <dd><Icon icon={MapPin} size="md" />{appointment.location}</dd>
          </div>
        {/if}
      </dl>
      {#if appointment.description}
        <p class="description">{appointment.description}</p>
      {/if}
    </section>

    <ResponseBlock {appointment} onsaved={responded} onstale={stale} />
    {#if appointment.kind !== "deadline"}
      <ResponseSummary appointmentId={appointment.id} refresh={refreshSummary} onstale={stale} />
      <MessageSection {appointment} onstale={stale} />
    {/if}
  {/if}

  <AppointmentEditDialog
    bind:open={editOpen}
    {id}
    onsaved={(appointment) => applied(appointment, t("appointment-updated", { title: appointment.title }))}
    onstale={stale}
    onclose={() => dialogClosed("[data-appointment-edit], [data-appointment-more]")}
  />
  <AppointmentCancelDialog
    bind:open={cancelOpen}
    {id}
    title={view.kind === "ready" ? view.appointment.title : ""}
    oncancelled={(appointment) => applied(appointment, t("appointment-cancel-done", { title: appointment.title }))}
    onstale={stale}
    onclose={() => dialogClosed("[data-appointment-more]")}
  />
  <AppointmentReinstateDialog
    bind:open={reinstateOpen}
    {id}
    title={view.kind === "ready" ? view.appointment.title : ""}
    onreinstated={(appointment) => applied(appointment, t("appointment-reinstated", { title: appointment.title }))}
    onstale={stale}
    onclose={() => dialogClosed("[data-appointment-more]")}
  />
  <AppointmentDeleteDialog
    bind:open={deleteOpen}
    {id}
    title={view.kind === "ready" ? view.appointment.title : ""}
    when={view.kind === "ready" ? whenText(view.appointment) : ""}
    {cancelled}
    ondeleted={deleted}
    onstale={stale}
    oninstead={() => {
      switching = true;
      deleteOpen = false;
      cancelOpen = true;
    }}
    onclose={() => {
      if (switching) switching = false;
      else void dialogClosed("[data-appointment-more]");
    }}
  />
</main>

<style>
  h1 {
    margin: 0;
    overflow-wrap: anywhere;
    hyphens: auto;
  }

  h1:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
    border-radius: var(--radius-md);
  }

  h1.cancelled {
    color: var(--text-secondary);
    text-decoration: line-through;
  }

  .top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    margin-bottom: var(--space-2);
  }

  .back {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    min-height: var(--size-control);
    font-family: var(--typography-nav-font-family), sans-serif;
    font-weight: var(--typography-weight-bold);
    text-decoration: none;
  }

  .back:hover {
    text-decoration: underline;
  }

  header {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    margin-bottom: var(--space-6);
  }

  .heading {
    min-width: 0;
  }

  .team {
    margin: 0 0 var(--space-1);
    color: var(--text-secondary);
    font-size: var(--typography-body-s-semibold-font-size);
    line-height: var(--typography-body-s-semibold-line-height);
    font-weight: var(--typography-body-s-semibold-font-weight);
  }

  /* Neben der Kachel bleiben auf 320 px rund 200 px: Mobil ist der Titel eine Stufe kleiner (Wireframe S239). */
  @media (max-width: 767px) {
    h1 {
      font-size: var(--typography-heading-h2-font-size);
      line-height: var(--typography-heading-h2-line-height);
      font-weight: var(--typography-heading-h2-font-weight);
    }
  }

  .card {
    box-sizing: border-box;
    margin-top: var(--space-6);
    padding: var(--space-5);
    border: 1px solid var(--border-default);
    border-radius: var(--radius-2xl);
    background: var(--bg-surface);
  }

  .notice {
    margin-top: var(--space-6);
  }

  .top + .notice {
    margin: 0 0 var(--space-4);
  }

  dl {
    display: grid;
    gap: var(--space-3);
    margin: 0;
  }

  dd {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    margin: 0;
    color: var(--text-primary);
    font-size: var(--typography-body-m-semibold-font-size);
    line-height: var(--typography-body-m-semibold-line-height);
    font-weight: var(--typography-body-m-semibold-font-weight);
    overflow-wrap: anywhere;
  }

  .zone {
    display: block;
    color: var(--text-secondary);
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
    font-weight: var(--typography-body-s-regular-font-weight);
  }

  dd :global(svg) {
    color: var(--text-brand);
  }

  .description {
    margin: var(--space-3) 0 0;
    padding-top: var(--space-3);
    border-top: 1px solid var(--border-default);
    white-space: pre-wrap;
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

  .loading {
    margin-bottom: var(--space-3);
    color: var(--text-muted);
    font-size: var(--typography-body-s-regular-font-size);
  }

  .skeleton {
    display: flex;
    align-items: center;
    gap: var(--space-4);
  }

  .tile {
    flex: none;
    width: var(--size-date-tile-large);
    height: var(--size-date-tile-large);
    border-radius: var(--radius-xl);
    background: var(--bg-muted);
  }

  .bars {
    display: grid;
    gap: var(--space-2);
    flex: 1;
  }

  .bars span {
    height: var(--space-4);
    border-radius: var(--radius-md);
    background: var(--bg-muted);
  }

  .stack {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }
</style>
