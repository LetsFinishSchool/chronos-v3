<script lang="ts">
  import { Check, RefreshCw } from "@lucide/svelte";
  import { tick, untrack } from "svelte";
  import Alert from "#lib/components/Alert.svelte";
  import Button from "#lib/components/Button.svelte";
  import Dialog from "#lib/components/Dialog.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import TextArea from "#lib/components/TextArea.svelte";
  import TextField from "#lib/components/TextField.svelte";
  import { t } from "#lib/i18n";
  import { getAppointment, updateAppointment, type AppointmentDetail } from "./api";
  import DateTimeFields from "./DateTimeFields.svelte";
  import { fieldMessage } from "./field-messages";
  import {
    DESCRIPTION_MAX_CHARS,
    LOCATION_MAX_CHARS,
    TITLE_MAX_CHARS,
    changesOf,
    firstError,
    formError,
    localTime,
    validate,
    valuesFromAppointment,
    zonePreview,
    type FormErrors,
    type FormField,
    type FormValues,
  } from "./form";

  type Props = {
    open?: boolean;
    /** Kennung des Termins; der Dialog holt beim Öffnen den aktuellen Stand selbst. */
    id: string;
    /** Wird nach dem Speichern aufgerufen, bevor der Dialog schließt. */
    onsaved: (appointment: AppointmentDetail) => void;
    /** Der Termin wurde inzwischen abgesagt oder ist nicht mehr verfügbar: Die Seite dahinter ist veraltet. */
    onstale: () => void;
    onclose?: () => void;
  };

  let { open = $bindable(false), id, onsaved, onstale, onclose }: Props = $props();

  // `maxlength` zählt UTF-16-Einheiten: 100 Zeichen belegen bis zu 200. Die Grenze hält nur Unsinn fern, geprüft wird in `validate`.
  const UTF16_PER_CHAR = 2;

  type Stage = "loading" | "load-error" | "gone" | "cancelled" | "form";

  const formId = $props.id();
  let form = $state<HTMLFormElement>();
  let stage = $state<Stage>("loading");
  let appointment = $state<AppointmentDetail>();
  let initial: FormValues | undefined;
  let values = $state<FormValues>(blank());
  let errors = $state<FormErrors>({});
  let failed = $state(false);
  let busy = $state(false);
  let failedAlert = $state<HTMLElement>();
  // Schließt die Person den Dialog während einer Anfrage, gehört die späte Antwort zu einem früheren Öffnen.
  let session = 0;

  const ranged = $derived(values.kind === "ranged");
  const preview = $derived(appointment ? zonePreview(values, appointment.time_zone) : undefined);
  const message = (field: FormField) => fieldMessage(errors, field, ranged);

  function blank(): FormValues {
    return { kind: "ranged", title: "", teamId: "", startDate: "", startTime: "", endDate: "", endTime: "", location: "", description: "" };
  }

  $effect(() => {
    if (!open) return;
    // Ändert sich während des Öffnens etwas anderes, soll die Eingabe bleiben.
    untrack(() => {
      session += 1;
      void load();
    });
  });

  async function load() {
    const mine = session;
    stage = "loading";
    errors = {};
    failed = false;
    busy = false;
    let next: Stage;
    try {
      const result = await getAppointment(id);
      if (result.kind === "not-found") {
        next = "gone";
      } else if (result.appointment.status === "cancelled") {
        next = "cancelled";
      } else {
        appointment = result.appointment;
        initial = valuesFromAppointment(result.appointment);
        values = { ...initial };
        next = "form";
      }
    } catch {
      next = "load-error";
    }
    if (mine !== session) return;
    stage = next;
    if (next === "gone" || next === "cancelled") onstale();
    await tick();
    focusStart();
  }

  // Das Dialog-Element öffnet sich in seinem eigenen Effekt; erst danach sind die Felder fokussierbar.
  function focusStart() {
    if (stage === "form") focusField("title");
    else if (stage === "load-error") document.querySelector<HTMLElement>("[data-edit-retry]")?.focus();
    else if (stage === "gone" || stage === "cancelled") document.querySelector<HTMLElement>("[data-edit-close]")?.focus();
  }

  function focusField(field: FormField) {
    form?.querySelector<HTMLElement>(`[data-field="${field}"]`)?.focus();
  }

  function clear(...fields: FormField[]) {
    for (const field of fields) delete errors[field];
  }

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (busy || stage !== "form" || !appointment || !initial) return;
    failed = false;
    errors = validate(values);
    const invalid = firstError(errors);
    if (invalid) return focusField(invalid);

    const changes = changesOf(initial, values);
    if (Object.keys(changes).length === 0) {
      open = false;
      return;
    }

    busy = true;
    const mine = session;
    const result = await updateAppointment(appointment.id, changes);
    if (mine !== session) return;
    if (result.kind === "updated") {
      onsaved(result.appointment);
      busy = false;
      open = false;
      return;
    }

    busy = false;
    if (result.kind === "invalid") {
      const { field, error } = formError(result.field, result.reason);
      errors = { [field]: error };
    } else if (result.kind === "cancelled" || result.kind === "gone") {
      stage = result.kind;
      onstale();
    } else {
      failed = true;
    }
    // Die Felder sind erst nach dem nächsten Rendern wieder aktiv; vorher ignoriert focus() sie.
    await tick();
    if (result.kind === "invalid") focusField(formError(result.field, result.reason).field);
    else if (result.kind === "failed") failedAlert?.focus();
    else focusStart();
  }
</script>

<Dialog bind:open title={t("appointment-edit-title")} {busy} {onclose}>
  {#if stage === "loading"}
    <div class="loading">
      <div role="status">{t("appointment-edit-loading")}</div>
      <div class="skeleton" aria-hidden="true"><span></span><span></span></div>
    </div>
  {:else if stage === "load-error"}
    <div class="stack">
      <Alert variant="danger">{t("appointment-edit-load-error")}</Alert>
      <div>
        <Button variant="secondary" data-edit-retry onclick={load}><span class="with-icon"><Icon icon={RefreshCw} />{t("appointments-retry")}</span></Button>
      </div>
    </div>
  {:else if stage === "gone" || stage === "cancelled"}
    <Alert variant="warning">{t(stage === "gone" ? "appointment-gone" : "appointment-edit-cancelled")}</Alert>
  {:else if appointment}
    <form id={formId} bind:this={form} onsubmit={submit} novalidate>
      <TextField
        label={t("appointment-kind-label")}
        value={t(values.kind === "ranged" ? "appointment-kind-ranged" : "appointment-kind-point")}
        hint={t("appointment-edit-readonly")}
        readonly
      />
      <TextField label={t("appointment-team-label")} value={appointment.team_name} hint={t("appointment-edit-readonly")} readonly />

      <TextField
        label={t("appointment-title-label")}
        bind:value={values.title}
        hint={t("appointment-title-hint", { max: TITLE_MAX_CHARS })}
        error={message("title")}
        disabled={busy}
        maxlength={TITLE_MAX_CHARS * UTF16_PER_CHAR}
        autocomplete="off"
        data-field="title"
        oninput={() => clear("title")}
      />

      <DateTimeFields
        legend={ranged ? t("appointment-start-label") : t("appointment-point-label")}
        bind:date={values.startDate}
        bind:time={values.startTime}
        error={message("start")}
        disabled={busy}
        field="start"
        oninput={() => clear("start", "end")}
      />
      {#if ranged}
        <DateTimeFields
          legend={t("appointment-end-label")}
          bind:date={values.endDate}
          bind:time={values.endTime}
          error={message("end")}
          disabled={busy}
          field="end"
          oninput={() => clear("start", "end")}
        />
      {/if}
      <p class="timezone">{t("appointment-edit-timezone", { zone: appointment.time_zone })}</p>
      {#if preview}<p class="timezone">{preview}</p>{/if}

      <TextField
        label={t("appointment-location-label")}
        bind:value={values.location}
        hint={t("appointment-location-hint", { max: LOCATION_MAX_CHARS })}
        error={message("location")}
        disabled={busy}
        maxlength={LOCATION_MAX_CHARS * UTF16_PER_CHAR}
        autocomplete="off"
        data-field="location"
        oninput={() => clear("location")}
      />
      <TextArea
        label={t("appointment-description-label")}
        bind:value={values.description}
        hint={t("appointment-description-hint", { max: DESCRIPTION_MAX_CHARS })}
        error={message("description")}
        disabled={busy}
        maxlength={DESCRIPTION_MAX_CHARS * UTF16_PER_CHAR}
        data-field="description"
        oninput={() => clear("description")}
      />

      {#if failed}<Alert variant="danger" bind:ref={failedAlert}>{t("appointment-edit-error")}</Alert>{/if}
    </form>
  {/if}
  {#snippet actions()}
    {#if stage === "gone" || stage === "cancelled"}
      <Button variant="secondary" data-edit-close onclick={() => (open = false)}>{t("dialog-close")}</Button>
    {:else}
      <Button variant="secondary" disabled={busy} onclick={() => (open = false)}>{t("button-cancel")}</Button>
      <Button type="submit" form={formId} loading={busy} disabled={stage !== "form"}>
        {#if busy}
          {t("button-loading")}
        {:else}
          <span class="with-icon"><Icon icon={Check} />{t("appointment-edit-submit")}</span>
        {/if}
      </Button>
    {/if}
  {/snippet}
</Dialog>

<style>
  form,
  .stack {
    display: grid;
    gap: var(--space-4);
  }

  /* Im Dialog füllen alle Felder die Breite, sonst stünden Titel und Team schmaler als das Paar aus Datum und Uhrzeit. */
  form :global(.field),
  form :global(fieldset) {
    max-width: none;
  }

  .timezone {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
  }

  .loading {
    display: grid;
    gap: var(--space-2);
    color: var(--text-muted);
    font-size: var(--typography-body-s-regular-font-size);
  }

  .skeleton {
    display: grid;
    gap: var(--space-3);
  }

  .skeleton span {
    height: calc(2 * var(--space-4));
    border-radius: var(--radius-md);
    background: var(--bg-muted);
  }

  .with-icon {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
  }
</style>
