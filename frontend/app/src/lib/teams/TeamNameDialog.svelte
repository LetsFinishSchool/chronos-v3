<script lang="ts">
  import type { LucideIcon } from "@lucide/svelte";
  import { tick, untrack } from "svelte";
  import Alert from "#lib/components/Alert.svelte";
  import Button from "#lib/components/Button.svelte";
  import Dialog from "#lib/components/Dialog.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import TextField from "#lib/components/TextField.svelte";
  import { t } from "#lib/i18n";
  import { TEAM_NAME_MAX_CHARS, validateTeamName, type NameError } from "#lib/teams/name";

  export type SaveResult = { kind: "saved" } | { kind: "invalid-name"; error: NameError } | { kind: "not-permitted" } | { kind: "failed" };

  type Props = {
    open?: boolean;
    title: string;
    submitLabel: string;
    submitIcon: LucideIcon;
    /** Vorbelegung des Feldes beim Öffnen. */
    initialName?: string;
    /** Meldung im Dialog bei einem Serverfehler. */
    failedText: string;
    /** Meldung im Dialog, wenn der Server die Aktion für diese Person ablehnt; ohne Angabe gilt `failedText`. */
    notPermittedText?: string;
    save: (name: string) => Promise<SaveResult>;
    onsaved?: () => void;
    onclose?: () => void;
  };

  let {
    open = $bindable(false),
    title,
    submitLabel,
    submitIcon,
    initialName = "",
    failedText,
    notPermittedText = failedText,
    save,
    onsaved,
    onclose,
  }: Props = $props();

  // `maxlength` zählt UTF-16-Einheiten: 32 Zeichen belegen bis zu 64. Die Grenze hier hält nur Unsinn fern, geprüft wird in validateTeamName.
  const INPUT_MAX_UTF16 = TEAM_NAME_MAX_CHARS * 2;

  const formId = $props.id();
  let form = $state<HTMLFormElement>();
  let name = $state("");
  let nameError = $state<NameError>();
  let saveFailed = $state<"failed" | "not-permitted">();
  let busy = $state(false);
  // Schließt der Nutzer den Dialog während des Speicherns, gehört die späte Antwort zu einem früheren Öffnen.
  let session = 0;

  const errorText = $derived(
    nameError === "required"
      ? t("team-name-error-required")
      : nameError === "too-long"
        ? t("team-name-error-too-long", { max: TEAM_NAME_MAX_CHARS })
        : undefined,
  );

  $effect(() => {
    if (!open) return;
    // Ändert sich die Vorbelegung bei geöffnetem Dialog, soll die Eingabe bleiben.
    name = untrack(() => initialName);
    nameError = undefined;
    saveFailed = undefined;
    busy = false;
    session += 1;
    // Das Dialog-Element öffnet sich in seinem eigenen Effekt; erst danach ist das Feld fokussierbar.
    void tick().then(focusName);
  });

  function focusName() {
    form?.querySelector("input")?.focus();
  }

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (busy) return;
    saveFailed = undefined;
    nameError = validateTeamName(name);
    if (nameError) return focusName();

    busy = true;
    const mine = session;
    const result = await save(name);
    if (result.kind === "saved") onsaved?.();
    if (mine !== session) return;

    busy = false;
    if (result.kind === "saved") {
      open = false;
      return;
    }
    if (result.kind === "invalid-name") nameError = result.error;
    else saveFailed = result.kind;
    // Das Feld ist erst nach dem nächsten Rendern wieder aktiv; vorher ignoriert focus() es.
    await tick();
    focusName();
  }
</script>

<Dialog bind:open {title} {onclose}>
  <form id={formId} bind:this={form} onsubmit={submit} novalidate>
    <TextField
      label={t("team-name-label")}
      bind:value={name}
      hint={t("team-name-hint", { max: TEAM_NAME_MAX_CHARS })}
      error={errorText}
      disabled={busy}
      maxlength={INPUT_MAX_UTF16}
      autocomplete="off"
      oninput={() => (nameError = undefined)}
    />
    {#if saveFailed}
      <div class="failed"><Alert variant="danger">{saveFailed === "failed" ? failedText : notPermittedText}</Alert></div>
    {/if}
  </form>
  {#snippet actions()}
    <Button variant="secondary" disabled={busy} onclick={() => (open = false)}>{t("button-cancel")}</Button>
    <Button type="submit" form={formId} loading={busy}>
      {#if busy}
        {t("button-loading")}
      {:else}
        <span class="submit"><Icon icon={submitIcon} />{submitLabel}</span>
      {/if}
    </Button>
  {/snippet}
</Dialog>

<style>
  .failed {
    margin-top: var(--space-4);
  }

  .submit {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
  }
</style>
