<script lang="ts">
  import { tick } from "svelte";
  import AccountStep from "./AccountStep.svelte";
  import ChoiceStep from "./ChoiceStep.svelte";
  import DeniedStep from "./DeniedStep.svelte";
  import Frame from "./Frame.svelte";
  import type { GuestFlow, GuestPage } from "./flow.svelte";
  import { t } from "./i18n";
  import JoinedStep from "./JoinedStep.svelte";
  import NameStep from "./NameStep.svelte";
  import ReturnLinkCard from "./ReturnLinkCard.svelte";

  let { flow, page }: { flow: GuestFlow; page: GuestPage } = $props();

  // Der Fokus folgt dem Wechsel zwischen den Zuständen auf die Überschrift (ADR-007 N4). Bis zur ersten Eingabe bleibt er am Anfang der Seite: Der erste Aufbau ist kein Seitenwechsel, und ein Rahmen um die Überschrift wäre dort Lärm.
  const view = $derived(flow.view);
  let interacted = false;
  $effect(() => {
    void view.name;
    if (!interacted) return;
    void tick().then(() => document.querySelector<HTMLElement>("[data-focus]")?.focus());
  });
</script>

<svelte:window
  onpointerdown={() => (interacted = true)}
  onkeydown={() => (interacted = true)}
  onpageshow={(event) => event.persisted && flow.resume()}
/>

<Frame>
  {#key view.name}
    {#if view.name === "loading"}
      <p role="status">{t("guest-loading")}</p>
    {:else if view.name === "invalid"}
      <h1 tabindex="-1" data-focus>{t("guest-invalid-title")}</h1>
      <p>{t("guest-invalid-text")}</p>
    {:else if view.name === "unavailable"}
      <p role="alert" tabindex="-1" data-focus>{t("guest-save-error")}</p>
      <button type="button" class="g-button" onclick={() => void flow.start()}>{t("guest-retry")}</button>
    {:else if view.name === "choice"}
      <ChoiceStep {flow} link={view.link} />
    {:else if view.name === "name"}
      <NameStep {flow} link={view.link} canGoBack={view.canGoBack} showOnlyNote={page === "join"} />
    {:else if view.name === "account"}
      <AccountStep {flow} link={view.link} accountName={view.accountName} />
    {:else if view.name === "denied"}
      <DeniedStep {flow} link={view.link} />
    {:else if view.name === "joined"}
      <JoinedStep title={view.link.title} teamId={view.teamId} alreadyMember={view.alreadyMember} />
    {:else}
      <h1 tabindex="-1" data-focus>{t("guest-ready-title")}</h1>
      <p>{t("guest-ready-text")}</p>
      <ReturnLinkCard {flow} />
    {/if}
  {/key}
</Frame>
