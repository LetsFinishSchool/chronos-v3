<script lang="ts">
  import { language } from "#lib/i18n";

  type Props = {
    /** `Date` oder Epochenmikrosekunden wie in der API. */
    at: Date | number;
    /** IANA-Zeitzone, in der Tag und Monat gelten. */
    timeZone: string;
    size?: "default" | "large";
  };

  let { at, timeZone, size = "default" }: Props = $props();

  const date = $derived(at instanceof Date ? at : new Date(Math.floor(at / 1000)));
  const parts = $derived.by(() => {
    const format = (options: Intl.DateTimeFormatOptions) =>
      new Intl.DateTimeFormat(language(), { ...options, timeZone }).format(date);
    return {
      weekday: format({ weekday: "short" }),
      day: format({ day: "numeric" }),
      month: format({ month: "short" }),
    };
  });
</script>

<!-- Das volle Datum steht als Text an der Stelle der Kachel (K-012), sie selbst ist nur Zierde. -->
<span class="tile {size}" aria-hidden="true">
  <span class="caption">{parts.weekday}</span>
  <span class="day">{parts.day}</span>
  <span class="caption">{parts.month}</span>
</span>

<style>
  .tile {
    display: inline-flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    flex: none;
    text-align: center;
    box-sizing: border-box;
    inline-size: var(--size-date-tile);
    block-size: var(--size-date-tile);
    border-radius: var(--radius-lg);
    background: var(--bg-muted);
    color: var(--text-primary);
  }

  .large {
    inline-size: var(--size-date-tile-large);
    block-size: var(--size-date-tile-large);
    border-radius: var(--radius-xl);
    background: var(--bg-accent);
    color: var(--text-on-accent);
  }

  .caption {
    color: var(--text-secondary);
    font-family: var(--typography-nav-compact-font-family);
    font-size: var(--typography-nav-compact-font-size);
    line-height: var(--typography-nav-compact-line-height);
    font-weight: var(--typography-nav-compact-font-weight);
  }

  .large .caption {
    color: inherit;
  }

  .day {
    font-family: var(--typography-heading-h3-font-family);
    font-size: var(--typography-heading-h3-font-size);
    line-height: var(--typography-heading-h3-line-height);
    font-weight: var(--typography-heading-h3-font-weight);
  }

  .large .day {
    font-family: var(--typography-heading-h2-font-family);
    font-size: var(--typography-heading-h2-font-size);
    line-height: var(--typography-heading-h2-line-height);
    font-weight: var(--typography-heading-h2-font-weight);
  }
</style>
