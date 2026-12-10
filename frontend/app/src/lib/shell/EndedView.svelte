<script lang="ts">
  import Alert from "#lib/components/Alert.svelte";
  import Button from "#lib/components/Button.svelte";
  import { t } from "#lib/i18n";
  import { handleLoginClick, loginHref } from "#lib/session";

  let notice = $state<HTMLElement>();

  // Die Meldung ersetzt die Seite; die Person soll sie wahrnehmen, ohne danach suchen zu müssen.
  $effect(() => {
    notice?.focus();
  });
</script>

<svelte:head>
  <title>{t("start-title")}</title>
</svelte:head>

<main>
  <h1>{t("start-title")}</h1>
  <div class="notice"><Alert variant="info" bind:ref={notice}>{t("auth-signed-out")}</Alert></div>
  <Button href={loginHref()} onclick={handleLoginClick}>{t("auth-relogin")}</Button>
</main>

<style>
  .notice {
    margin-bottom: var(--space-4);
  }
</style>
