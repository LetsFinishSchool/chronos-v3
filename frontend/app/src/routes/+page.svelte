<script lang="ts">
  import { t } from "#lib/i18n";
</script>

<svelte:head>
  <title>{t("start-title")}</title>
</svelte:head>

<main>
  <h1>{t("start-title")}</h1>
  <p>{t("start-intro")}</p>
  <p><a href="/teams">{t("teams-title")}</a></p>
</main>
