<script lang="ts">
  import { RefreshCw } from "@lucide/svelte";
  import { onMount, tick } from "svelte";
  import Alert from "#lib/components/Alert.svelte";
  import Button from "#lib/components/Button.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import { t } from "#lib/i18n";
  import {
    confirmEmail,
    dropToken,
    keepToken,
    pendingToken,
    tokenFromHash,
    type ConfirmResult,
  } from "#lib/profile/email-confirmation";
  import { redirectToLogin, session } from "#lib/session";

  type View = "waiting" | "confirming" | ConfirmResult;

  let view = $state<View>("waiting");
  let token = $state<string>();
  let heading = $state<HTMLElement>();
  let started = false;
  let round = $state(0);

  function store(): Storage | undefined {
    try {
      return window.sessionStorage;
    } catch {
      return undefined;
    }
  }

  // Das Token verlässt die Adresszeile sofort; bis zum Ergebnis liegt es in der Browsersitzung (siehe email-confirmation.ts).
  function takeToken() {
    const fromLink = tokenFromHash(window.location.hash);
    if (fromLink) {
      keepToken(store(), fromLink);
      history.replaceState(history.state, "", window.location.pathname + window.location.search);
    }
    return fromLink ?? pendingToken(store());
  }

  function intake() {
    started = false;
    round += 1;
    token = takeToken();
    view = token ? "waiting" : "invalid";
  }

  onMount(intake);

  async function confirm() {
    if (!token) return;
    view = "confirming";
    const mine = round;
    const result = await confirmEmail(token);
    // Ein zweiter Link im selben Tab hat inzwischen neu begonnen; dessen Ergebnis gilt.
    if (mine !== round) return;
    // Bei `failed` (und bei einer Weiterleitung zur Anmeldung nach 401) bleibt das Token für den nächsten Versuch.
    if (result !== "failed") dropToken(store());
    view = result;
    await tick();
    heading?.focus();
  }

  $effect(() => {
    void round;
    if (!token || started) return;
    if (session.status === "signed-out") {
      started = true;
      redirectToLogin();
    } else if (session.status === "signed-in") {
      started = true;
      void confirm();
    }
  });
</script>

<!-- Ein zweiter Link im selben Tab ändert nur das Fragment; die Seite lädt dann nicht neu. -->
<svelte:window onhashchange={() => tokenFromHash(window.location.hash) && intake()} />

<svelte:head>
  <title>{t("email-confirm-title")}</title>
</svelte:head>

<main>
  <h1 bind:this={heading} tabindex="-1">{t("email-confirm-title")}</h1>

  {#if view === "confirmed"}
    <div class="stack">
      <Alert variant="success">{t("email-confirm-done")}</Alert>
      <div><Button href="/profil">{t("email-confirm-to-profile")}</Button></div>
    </div>
  {:else if view === "invalid"}
    <div class="stack">
      <Alert variant="danger">{t("email-confirm-invalid")} {t("email-confirm-invalid-hint")}</Alert>
      <div><Button variant="secondary" href="/profil">{t("email-confirm-to-profile")}</Button></div>
    </div>
  {:else if view === "failed"}
    <div class="stack">
      <Alert variant="danger">{t("email-confirm-error")}</Alert>
      <div>
        <Button variant="secondary" onclick={confirm}><Icon icon={RefreshCw} />{t("email-confirm-retry")}</Button>
      </div>
    </div>
  {:else}
    <p role="status" aria-busy="true">{t("email-confirm-loading")}</p>
  {/if}
</main>

<style>
  h1:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }

  .stack {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
  }
</style>
