<script lang="ts">
  import Alert from "#lib/components/Alert.svelte";
  import { t } from "#lib/i18n";
  import { personZone } from "./zone";

  // Nur dort einzubinden, wo Zeiten stehen. Ohne bekannte Zone des Geräts nennt jede Zeit die des Termins.
  const known = personZone() !== null;
</script>

{#if !known}
  <div class="notice"><Alert variant="info">{t("appointments-zone-unknown")}</Alert></div>
{/if}

<style>
  .notice {
    margin-bottom: var(--space-4);
  }
</style>
