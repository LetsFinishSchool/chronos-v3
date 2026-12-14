<script lang="ts">
  import { t } from "#lib/i18n";

  let { variant = "full", staging = false }: { variant?: "full" | "mark"; staging?: boolean } = $props();
</script>

<div class="brand" class:staging>
  {#if staging}
    <span class="band">{t("env-staging")}</span>
  {/if}
  {#if variant === "mark"}
    <img class="mark" src="/bildmarke.svg" alt={t("app-name")} width="32" height="32" />
  {:else}
    <picture>
      <source srcset="/logo-dunkel.svg" media="(prefers-color-scheme: dark)" />
      <img class="lockup" src="/logo-hell.svg" alt={t("app-name")} width="115" height="32" />
    </picture>
  {/if}
</div>

<style>
  .brand {
    display: inline-flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-1);
    min-width: 0;
  }

  img {
    display: block;
    width: auto;
  }

  .mark,
  .lockup {
    height: 32px;
  }

  /* Mit Band bleibt die Kopfzeile (48 px) gleich hoch: 16 + 4 + 28. */
  .staging :is(.mark, .lockup) {
    height: 28px;
  }

  .band {
    align-self: stretch;
    display: flex;
    justify-content: center;
    padding: 0 var(--space-2);
    border-radius: var(--radius-full);
    background: var(--bg-staging);
    color: var(--text-on-staging);
    font-size: var(--typography-caption-font-size);
    line-height: var(--typography-caption-line-height);
    font-weight: var(--typography-weight-bold);
    letter-spacing: var(--typography-tracking-band);
    text-transform: uppercase;
  }
</style>
