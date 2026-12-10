<script lang="ts">
  import { page } from "$app/state";
  import Alert from "#lib/components/Alert.svelte";
  import Button from "#lib/components/Button.svelte";
  import { t } from "#lib/i18n";
  import { handleLoginClick, loginHref, session } from "#lib/session";

  // `/?login=…` setzt der Server nach einer gescheiterten Anmeldung (siehe `crates/web/src/auth`).
  const failure = $derived.by(() => {
    const reason = page.url.searchParams.get("login");
    return reason === "failed" || reason === "denied" ? reason : undefined;
  });

  let alert = $state<HTMLElement>();

  $effect(() => {
    alert?.focus();
  });
</script>

<svelte:head>
  <title>{t("start-title")}</title>
</svelte:head>

<main>
  <h1>{t("start-title")}</h1>
  {#if failure}
    <div class="notice">
      <Alert variant={failure === "failed" ? "danger" : "warning"} bind:ref={alert}>
        {t(failure === "failed" ? "auth-failed" : "auth-denied")}
      </Alert>
    </div>
    <Button href={loginHref()} onclick={handleLoginClick}>{t("auth-relogin")}</Button>
  {:else}
    <p>{t("start-intro")}</p>
    <p><a href="/teams">{t("teams-title")}</a></p>
    {#if session.status === "signed-out"}
      <Button href={loginHref()} onclick={handleLoginClick}>{t("auth-login")}</Button>
    {/if}
  {/if}
</main>

<style>
  .notice {
    margin-bottom: var(--space-4);
  }
</style>
