<script lang="ts">
  import { ArrowRight, CircleX } from "@lucide/svelte";
  import { GUEST_NAME_MAX_CHARS } from "@chronos/api";
  import type { GuestFlow, Link } from "./flow.svelte";
  import { t } from "./i18n";
  import Notice from "./Notice.svelte";

  let { flow, link, canGoBack, showOnlyNote }: { flow: GuestFlow; link: Link; canGoBack: boolean; showOnlyNote: boolean } = $props();

  const isTeam = $derived(link.kind === "team");
  const error = $derived(
    flow.problem === undefined
      ? undefined
      : flow.problem === "empty"
        ? t("guest-name-error-required")
        : t("guest-name-error-too-long", { max: GUEST_NAME_MAX_CHARS }),
  );

  function submit(event: SubmitEvent) {
    event.preventDefault();
    void flow.submit();
  }
</script>

{#if canGoBack}
  <button type="button" class="g-link" onclick={() => flow.goBack()}>{t("guest-back")}</button>
{/if}
<p class="g-eyebrow">{t("guest-invited")}</p>
<h1 tabindex="-1" data-focus>{link.title}</h1>
<p>{isTeam ? t("guest-team-intro", { title: link.title }) : t("guest-appointment-intro")}</p>
{#if showOnlyNote && link.guestsOnly}
  <Notice variant="info">{t("guest-team-only-note")}</Notice>
{/if}
<form class="g-form" onsubmit={submit} novalidate>
  <label for="guest-name">{t("guest-name-label")}</label>
  <input
    id="guest-name"
    class="g-control"
    type="text"
    name="name"
    autocomplete="name"
    placeholder={t("guest-name-placeholder")}
    bind:value={flow.name}
    aria-invalid={error === undefined ? undefined : "true"}
    aria-describedby={error === undefined ? "guest-name-hint" : "guest-name-hint guest-name-error"}
  />
  <p id="guest-name-hint" class="g-hint">
    {isTeam ? t("guest-name-hint-team", { title: link.title }) : t("guest-name-hint-appointment")}
  </p>
  {#if error !== undefined}
    <p id="guest-name-error" class="g-error" role="alert"><CircleX class="g-icon" aria-hidden="true" />{error}</p>
  {/if}
  {#if flow.saveFailed}
    <Notice variant="danger">{t("guest-save-error")}</Notice>
  {/if}
  <button type="submit" class="g-button" disabled={flow.saving} aria-busy={flow.saving ? "true" : undefined}>
    {#if flow.saving}
      {t("guest-loading")}
    {:else}
      <ArrowRight class="g-icon" aria-hidden="true" />{t("guest-continue")}
    {/if}
  </button>
</form>
