<script lang="ts">
  import { Calendar } from "@lucide/svelte";
  import Icon from "#lib/components/Icon.svelte";
  import { t } from "#lib/i18n";
</script>

<div class="next-empty">
  <span class="next-icon" aria-hidden="true"><Icon icon={Calendar} size="lg" /></span>
  <div>
    <p class="next-title">{t("home-next-empty-title")}</p>
    <p class="next-text">{t("home-next-empty-text")}</p>
  </div>
</div>

<style>
  .next-empty {
    display: flex;
    align-items: flex-start;
    gap: var(--space-4);
    padding: var(--space-6);
    border: 1px solid var(--border-default);
    border-radius: var(--radius-2xl);
    background: var(--bg-surface);
    box-shadow: var(--shadow-glow);
  }

  .next-icon {
    display: grid;
    place-items: center;
    flex: none;
    width: var(--space-12);
    height: var(--space-12);
    border-radius: var(--radius-xl);
    background: var(--bg-accent);
    color: var(--text-on-accent);
  }

  .next-empty p {
    margin: 0;
  }

  .next-title {
    color: var(--text-primary);
    font-family: var(--typography-heading-h3-font-family), sans-serif;
    font-size: var(--typography-heading-h3-font-size);
    line-height: var(--typography-heading-h3-line-height);
    font-weight: var(--typography-heading-h3-font-weight);
  }

  .next-text {
    margin-top: var(--space-1);
  }
</style>
