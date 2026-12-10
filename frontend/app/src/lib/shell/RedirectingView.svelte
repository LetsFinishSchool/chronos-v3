<script lang="ts">
  import { t } from "#lib/i18n";
</script>

<svelte:head>
  <title>{t("app-name")}</title>
</svelte:head>

<main>
  <h1>{t("app-name")}</h1>
  <p class="redirecting" role="status">{t("auth-redirecting")}</p>
</main>

<style>
  .redirecting {
    color: var(--text-muted);
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
  }
</style>
