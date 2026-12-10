<script lang="ts">
  import { Plus } from "@lucide/svelte";
  import { tick } from "svelte";
  import Alert from "#lib/components/Alert.svelte";
  import Button from "#lib/components/Button.svelte";
  import Dialog from "#lib/components/Dialog.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import TextField from "#lib/components/TextField.svelte";
  import { t } from "#lib/i18n";
  import { createTeam } from "#lib/teams/api";
  import { TEAM_NAME_MAX_CHARS, validateTeamName, type NameError } from "#lib/teams/name";

  type Props = {
    open?: boolean;
    oncreated: () => void;
  };

  let { open = $bindable(false), oncreated }: Props = $props();

  // `maxlength` zählt UTF-16-Einheiten: 32 Zeichen belegen bis zu 64. Die Grenze hier hält nur Unsinn fern, geprüft wird in validateTeamName.
  const INPUT_MAX_UTF16 = TEAM_NAME_MAX_CHARS * 2;

  const formId = $props.id();
  let form = $state<HTMLFormElement>();
  let name = $state("");
  let nameError = $state<NameError>();
  let saveFailed = $state(false);
  let busy = $state(false);

  const errorText = $derived(
    nameError === "required"
      ? t("team-name-error-required")
      : nameError === "too-long"
        ? t("team-name-error-too-long", { max: TEAM_NAME_MAX_CHARS })
        : undefined,
  );

  $effect(() => {
    if (!open) return;
    name = "";
    nameError = undefined;
    saveFailed = false;
    // Das Dialog-Element öffnet sich in seinem eigenen Effekt; erst danach ist das Feld fokussierbar.
    void tick().then(focusName);
  });

  function focusName() {
    form?.querySelector("input")?.focus();
  }

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (busy) return;
    saveFailed = false;
    nameError = validateTeamName(name);
    if (nameError) return focusName();

    busy = true;
    const result = await createTeam(name);
    busy = false;
    if (result.kind === "created") {
      open = false;
      oncreated();
    } else if (result.kind === "invalid-name") {
      nameError = result.error;
      focusName();
    } else {
      saveFailed = true;
    }
  }
</script>

<Dialog bind:open title={t("team-create-title")}>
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
      <div class="failed"><Alert variant="danger">{t("team-create-error")}</Alert></div>
    {/if}
  </form>
  {#snippet actions()}
    <Button variant="secondary" disabled={busy} onclick={() => (open = false)}>{t("button-cancel")}</Button>
    <Button type="submit" form={formId} loading={busy}>
      {#if busy}
        {t("button-loading")}
      {:else}
        <span class="submit"><Icon icon={Plus} />{t("team-create-submit")}</span>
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
