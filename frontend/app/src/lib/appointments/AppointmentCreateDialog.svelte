<script lang="ts">
  import { Plus, RefreshCw } from "@lucide/svelte";
  import { tick, untrack } from "svelte";
  import Alert from "#lib/components/Alert.svelte";
  import Button from "#lib/components/Button.svelte";
  import Dialog from "#lib/components/Dialog.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import RadioGroup from "#lib/components/RadioGroup.svelte";
  import Select from "#lib/components/Select.svelte";
  import TextArea from "#lib/components/TextArea.svelte";
  import TextField from "#lib/components/TextField.svelte";
  import { t } from "#lib/i18n";
  import { listTeams } from "#lib/teams/api";
  import { createAppointment, type AppointmentDetail, type CreateField, type CreateFieldReason } from "./api";
  import DateTimeFields from "./DateTimeFields.svelte";
  import {
    DESCRIPTION_MAX_CHARS,
    LOCATION_MAX_CHARS,
    TITLE_MAX_CHARS,
    firstError,
    localTime,
    teamOptions,
    validate,
    type FieldError,
    type FormErrors,
    type FormField,
    type FormValues,
    type TeamOption,
  } from "./form";

  type Props = {
    open?: boolean;
    /** Wird nach dem Anlegen aufgerufen, bevor der Dialog schließt; die Seite lädt hier ihre Liste neu. */
    oncreated: (appointment: AppointmentDetail) => void | Promise<void>;
    onclose?: () => void;
  };

  let { open = $bindable(false), oncreated, onclose }: Props = $props();

  type Teams = { kind: "loading" } | { kind: "error" } | { kind: "ready"; options: TeamOption[] };

  // `maxlength` zählt UTF-16-Einheiten: 100 Zeichen belegen bis zu 200. Die Grenze hält nur Unsinn fern, geprüft wird in `validate`.
  const UTF16_PER_CHAR = 2;

  const blank = (): FormValues => ({
    kind: "ranged",
    title: "",
    teamId: "",
    startDate: "",
    startTime: "",
    endDate: "",
    endTime: "",
    location: "",
    description: "",
  });

  const formId = $props.id();
  let form = $state<HTMLFormElement>();
  let values = $state<FormValues>(blank());
  let errors = $state<FormErrors>({});
  let teams = $state<Teams>({ kind: "loading" });
  let denied = $state(false);
  let failed = $state(false);
  let busy = $state(false);
  let announcement = $state("");
  let failedAlert = $state<HTMLElement>();
  // Schließt die Person den Dialog während des Anlegens, gehört die späte Antwort zu einem früheren Öffnen.
  let session = 0;
  let latestTeams = 0;
  let announcedKind: FormValues["kind"] = "ranged";
  let lastStartDate = "";

  const empty = $derived(teams.kind === "ready" && teams.options.length === 0);
  const ranged = $derived(values.kind === "ranged");

  const kindOptions = $derived([
    { value: "ranged", label: t("appointment-kind-ranged"), description: t("appointment-kind-ranged-hint") },
    { value: "point", label: t("appointment-kind-point"), description: t("appointment-kind-point-hint") },
  ]);

  const MESSAGES: Record<FormField, Partial<Record<FieldError, () => string>>> = {
    title: {
      required: () => t("appointment-title-error-required"),
      "too-long": () => t("appointment-title-error-too-long", { max: TITLE_MAX_CHARS }),
    },
    team: { required: () => t("appointment-team-error-required") },
    start: { required: () => t(ranged ? "appointment-start-error-required" : "appointment-point-error-required") },
    end: { required: () => t("appointment-end-error-required"), "not-after-start": () => t("appointment-end-error-before-start") },
    location: { "too-long": () => t("appointment-location-error-too-long", { max: LOCATION_MAX_CHARS }) },
    description: { "too-long": () => t("appointment-description-error-too-long", { max: DESCRIPTION_MAX_CHARS }) },
  };

  function message(field: FormField): string | undefined {
    const error = errors[field];
    return error ? MESSAGES[field][error]?.() : undefined;
  }

  $effect(() => {
    if (!open) return;
    // Ändert sich während des Öffnens etwas anderes, soll die Eingabe bleiben.
    untrack(() => {
      values = blank();
      errors = {};
      denied = false;
      failed = false;
      busy = false;
      announcement = "";
      announcedKind = "ranged";
      lastStartDate = "";
      session += 1;
      void loadTeams().then(focusStart);
    });
  });

  // Wechselt die Art, ändern sich die Felder, ohne dass der Fokus wandert; Hilfstechnik bekommt es deshalb angesagt.
  $effect(() => {
    const kind = values.kind;
    if (kind === announcedKind) return;
    announcedKind = kind;
    announcement = t(kind === "ranged" ? "appointment-kind-announce-ranged" : "appointment-kind-announce-point");
  });

  // Das Dialog-Element öffnet sich in seinem eigenen Effekt; erst danach sind die Felder fokussierbar.
  async function focusStart() {
    await tick();
    if (empty) document.querySelector<HTMLElement>("[data-empty-go]")?.focus();
    else focusField("title");
  }

  function focusField(field: FormField) {
    form?.querySelector<HTMLElement>(`[data-field="${field}"]`)?.focus();
  }

  async function loadTeams() {
    const mine = ++latestTeams;
    teams = { kind: "loading" };
    let next: Teams;
    try {
      next = { kind: "ready", options: teamOptions(await listTeams()) };
    } catch {
      next = { kind: "error" };
    }
    if (mine !== latestTeams) return;
    teams = next;
    if (next.kind !== "ready") return;
    // Ein Team, das es nicht mehr gibt, ist abgewählt; ein einziges Team ist vorgewählt, ohne eine Wahl zu überschreiben.
    if (!next.options.some((option) => option.value === values.teamId)) values.teamId = "";
    if (values.teamId === "" && next.options.length === 1) values.teamId = next.options[0]!.value;
  }

  async function retryTeams() {
    await loadTeams();
    await tick();
    focusField("team");
  }

  function clear(...fields: FormField[]) {
    for (const field of fields) delete errors[field];
  }

  function startChanged(part: "date" | "time", value: string) {
    clear("start", "end");
    if (part === "time") return;
    // Das Ende übernimmt das Beginndatum, solange es noch nicht eigens gesetzt wurde.
    if (values.endDate === "" || values.endDate === lastStartDate) values.endDate = value;
    lastStartDate = value;
  }

  const SERVER_FIELDS: Record<CreateField, FormField> = {
    title: "title",
    location: "location",
    description: "description",
    starts: "start",
    ends: "end",
  };

  function serverError(reason: CreateFieldReason): FieldError {
    return reason === "too-long" || reason === "not-after-start" ? reason : "required";
  }

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (busy || teams.kind !== "ready") return;
    denied = false;
    failed = false;
    errors = validate(values);
    const invalid = firstError(errors);
    if (invalid) return focusField(invalid);

    busy = true;
    const mine = session;
    const startsLocal = localTime(values.startDate, values.startTime)!;
    const result = await createAppointment({
      teamId: values.teamId,
      kind: values.kind,
      title: values.title,
      startsLocal,
      endsLocal: ranged ? localTime(values.endDate, values.endTime) : undefined,
      location: values.location,
      description: values.description,
    });
    if (result.kind === "created") await oncreated(result.appointment);
    if (mine !== session) return;

    busy = false;
    if (result.kind === "created") {
      open = false;
      return;
    }
    if (result.kind === "invalid") {
      const field = SERVER_FIELDS[result.field];
      errors = { [field]: serverError(result.reason) };
    } else if (result.kind === "not-permitted") {
      denied = true;
      await loadTeams();
    } else {
      failed = true;
    }
    // Die Felder sind erst nach dem nächsten Rendern wieder aktiv; vorher ignoriert focus() sie.
    await tick();
    if (result.kind === "invalid") focusField(SERVER_FIELDS[result.field]);
    else if (result.kind === "not-permitted") empty ? await focusStart() : focusField("team");
    else failedAlert?.focus();
  }
</script>

<Dialog bind:open title={t("appointment-create-title")} {busy} {onclose}>
  {#if empty}
    <div class="empty">
      {#if denied}<Alert variant="warning">{t("appointment-create-denied")}</Alert>{/if}
      <p>{t("appointment-teams-empty")}</p>
    </div>
  {:else}
    <form id={formId} bind:this={form} onsubmit={submit} novalidate>
      <RadioGroup label={t("appointment-kind-label")} options={kindOptions} bind:value={() => values.kind, (kind) => (values.kind = kind as FormValues["kind"])} disabled={busy} />
      <span class="visually-hidden" aria-live="polite">{announcement}</span>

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

      <div class="team">
        {#if teams.kind === "ready"}
          <Select
            label={t("appointment-team-label")}
            placeholder={t("appointment-team-placeholder")}
            options={teams.options}
            bind:value={values.teamId}
            error={message("team")}
            disabled={busy}
            data-field="team"
            onchange={() => clear("team")}
          />
        {:else}
          <Select
            label={t("appointment-team-label")}
            placeholder={teams.kind === "loading" ? t("appointment-team-loading") : t("appointment-team-placeholder")}
            options={[]}
            value=""
            error={teams.kind === "error" ? t("appointment-team-error-load") : undefined}
            disabled
            aria-busy={teams.kind === "loading" ? "true" : undefined}
            data-field="team"
          />
          {#if teams.kind === "error"}
            <div>
              <Button variant="secondary" onclick={retryTeams}><span class="with-icon"><Icon icon={RefreshCw} />{t("appointment-teams-retry")}</span></Button>
            </div>
          {/if}
        {/if}
      </div>

      <DateTimeFields
        legend={ranged ? t("appointment-start-label") : t("appointment-point-label")}
        bind:date={values.startDate}
        bind:time={values.startTime}
        error={message("start")}
        disabled={busy}
        field="start"
        oninput={startChanged}
      />
      {#if ranged}
        <DateTimeFields
          legend={t("appointment-end-label")}
          bind:date={values.endDate}
          bind:time={values.endTime}
          error={message("end")}
          disabled={busy}
          field="end"
          oninput={() => clear("end")}
        />
      {/if}
      <p class="timezone">{t("appointment-timezone-hint")}</p>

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

      {#if denied}<Alert variant="warning">{t("appointment-create-denied")}</Alert>{/if}
      {#if failed}<Alert variant="danger" bind:ref={failedAlert}>{t("appointment-create-error")}</Alert>{/if}
    </form>
  {/if}
  {#snippet actions()}
    {#if empty}
      <Button variant="secondary" onclick={() => (open = false)}>{t("dialog-close")}</Button>
      <Button href="/teams" data-empty-go onclick={() => (open = false)}>{t("appointment-teams-go")}</Button>
    {:else}
      <Button variant="secondary" disabled={busy} onclick={() => (open = false)}>{t("button-cancel")}</Button>
      <Button type="submit" form={formId} loading={busy} disabled={teams.kind !== "ready"}>
        {#if busy}
          {t("button-loading")}
        {:else}
          <span class="with-icon"><Icon icon={Plus} />{t("appointment-create-submit")}</span>
        {/if}
      </Button>
    {/if}
  {/snippet}
</Dialog>

<style>
  form,
  .empty {
    display: grid;
    gap: var(--space-4);
  }

  /* Im Dialog füllen alle Felder die Breite, sonst stünden Titel und Team schmaler als das Paar aus Datum und Uhrzeit. */
  form :global(.field),
  form :global(fieldset) {
    max-width: none;
  }

  .empty p {
    margin: 0;
    color: var(--text-primary);
  }

  .team {
    display: grid;
    gap: var(--space-2);
  }

  .timezone {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
  }

  .with-icon {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
  }

  .visually-hidden {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
</style>
