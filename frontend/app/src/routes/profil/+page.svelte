<script lang="ts">
  import { Check, RefreshCw } from "@lucide/svelte";
  import { onMount, tick } from "svelte";
  import Alert from "#lib/components/Alert.svelte";
  import Button from "#lib/components/Button.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import Select from "#lib/components/Select.svelte";
  import TextField from "#lib/components/TextField.svelte";
  import { t } from "#lib/i18n";
  import {
    BROWSER_CHOICE,
    DISPLAY_NAME_MAX_CHARS,
    languageFromChoice,
    languageOptions,
    selectableLanguage,
    validateDisplayName,
    type NameError,
  } from "#lib/profile/form";
  import NotificationSettings from "#lib/notifications/NotificationSettings.svelte";
  import { loadProfile, profile, saveProfile } from "#lib/profile";

  const NAME_MESSAGES = { required: "profile-name-error-required", "too-long": "profile-name-error-too-long" } as const;

  let name = $state("");
  let choice = $state(BROWSER_CHOICE);
  let nameError = $state<NameError>();
  let saving = $state(false);
  let saved = $state(false);
  let failed = $state(false);
  let filled = false;
  let heading = $state<HTMLElement>();
  let nameField = $state<HTMLElement>();
  let form = $state<HTMLFormElement>();

  const options = $derived([{ value: BROWSER_CHOICE, label: t("profile-language-browser") }, ...languageOptions()]);

  // Die Eingaben werden einmal aus dem geladenen Profil gefüllt; ein späteres Neuladen überschreibt keine Eingabe.
  $effect(() => {
    if (profile.status !== "ready" || filled) return;
    filled = true;
    name = profile.displayName ?? "";
    choice = selectableLanguage(profile.language);
  });

  function edited() {
    saved = false;
    failed = false;
    nameError = undefined;
  }

  async function focusName() {
    await tick();
    nameField?.querySelector("input")?.focus();
  }

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (saving) return;
    edited();
    const invalid = validateDisplayName(name);
    if (invalid) {
      nameError = invalid;
      return focusName();
    }
    saving = true;
    const result = await saveProfile(name, languageFromChoice(choice));
    saving = false;
    // Der gesperrte Button hat den Fokus verloren; er kehrt zurück, damit Tastaturbedienung nicht von vorn beginnt.
    await tick();
    form?.querySelector<HTMLElement>("button[type=submit]")?.focus();
    if (result.kind === "saved") {
      name = result.profile.displayName ?? name.trim();
      saved = true;
    } else if (result.kind === "invalid-name") {
      nameError = result.error;
      await focusName();
    } else {
      failed = true;
    }
  }

  async function retry() {
    await loadProfile();
    await tick();
    heading?.focus();
  }

  onMount(() => void loadProfile());
</script>

<svelte:head>
  <title>{t("profile-title")}</title>
</svelte:head>

<main>
  <h1 bind:this={heading} tabindex="-1">{t("profile-title")}</h1>

  {#if profile.status === "error"}
    <div class="stack">
      <Alert variant="danger">{t("profile-load-error")}</Alert>
      <div>
        <Button variant="secondary" onclick={retry}>
          <span class="inline"><Icon icon={RefreshCw} /><span>{t("profile-retry")}</span></span>
        </Button>
      </div>
    </div>
  {:else if profile.status !== "ready"}
    <div aria-busy="true">
      <p class="visually-hidden" role="status">{t("list-loading")}</p>
      <div class="skeleton-form" aria-hidden="true">
        <span class="skeleton label"></span>
        <span class="skeleton control"></span>
        <span class="skeleton label"></span>
        <span class="skeleton control"></span>
      </div>
    </div>
  {:else}
    {#if saved}
      <div class="notice"><Alert variant="success" onclose={() => (saved = false)}>{t("profile-saved")}</Alert></div>
    {/if}
    <form bind:this={form} onsubmit={submit} novalidate>
      <div bind:this={nameField}>
        <TextField
          label={t("profile-name-label")}
          bind:value={name}
          placeholder={t("profile-name-placeholder")}
          maxlength={DISPLAY_NAME_MAX_CHARS}
          autocomplete="nickname"
          hint={t("profile-name-hint", { max: DISPLAY_NAME_MAX_CHARS })}
          error={nameError ? t(NAME_MESSAGES[nameError], { max: DISPLAY_NAME_MAX_CHARS }) : undefined}
          disabled={saving}
          oninput={edited}
        />
      </div>
      <Select label={t("profile-language-label")} {options} bind:value={choice} hint={t("profile-language-hint")} disabled={saving} onchange={edited} />
      {#if failed}
        <Alert variant="danger">{t("profile-save-error")}</Alert>
      {/if}
      <div>
        <Button type="submit" loading={saving}>{#if saving}{t("list-loading")}{:else}<span class="inline"><Icon icon={Check} />{t("profile-save")}</span>{/if}</Button>
      </div>
    </form>
    <p class="privacy">{t("profile-privacy")}</p>
  {/if}
  <NotificationSettings />
</main>

<style>
  h1:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }

  form,
  .stack {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
  }

  .inline {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
  }

  .notice {
    margin-bottom: var(--space-6);
  }

  .privacy {
    max-width: calc(var(--size-text-max) / 2);
    margin: var(--space-8) 0 0;
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
  }

  .visually-hidden {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  .skeleton-form {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    max-width: calc(var(--size-text-max) / 2);
  }

  .skeleton {
    background: var(--bg-muted);
    border-radius: var(--radius-full);
  }

  .skeleton.label {
    width: 120px;
    height: var(--space-3);
  }

  .skeleton.control {
    height: var(--size-control);
    margin-bottom: var(--space-3);
    border-radius: var(--radius-lg);
  }

  @media (prefers-reduced-motion: no-preference) {
    .skeleton {
      background: linear-gradient(90deg, var(--bg-muted) 0%, var(--bg-surface) 50%, var(--bg-muted) 100%) 0 0 / 200% 100%;
      animation: shimmer 1.4s linear infinite;
    }
  }

  @keyframes shimmer {
    to {
      background-position: -200% 0;
    }
  }
</style>
