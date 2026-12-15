<script lang="ts">
  import { ArrowRight } from "@lucide/svelte";
  import { page } from "$app/state";
  import Alert from "#lib/components/Alert.svelte";
  import Button from "#lib/components/Button.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import { t } from "#lib/i18n";
  import { handleLoginClick, loginHref } from "#lib/session";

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

<main class="start">
  <div class="glow" aria-hidden="true"><span></span><span></span><span></span></div>
  <div class="inner">
    <div class="copy">
      <h1>{t("start-title")}</h1>
      <p class="claim">{t("start-intro")}</p>
      {#if failure}
        <Alert variant={failure === "failed" ? "danger" : "warning"} bind:ref={alert}>
          {t(failure === "failed" ? "auth-failed" : "auth-denied")}
        </Alert>
      {/if}
      <div class="hero">
        <Button href={loginHref()} onclick={handleLoginClick}>
          {failure ? t("auth-relogin") : t("auth-login")}<Icon icon={ArrowRight} />
        </Button>
      </div>
    </div>
    <div class="art" aria-hidden="true">
      {#each [1, 2, 3] as number (number)}
        <div class="card card-{number}"><span class="dot"></span><span class="line"></span><span class="line short"></span></div>
      {/each}
    </div>
  </div>
</main>

<style>
  /* `size.wide-max` des Entwurfs ist (noch) kein Token der App; er gehört zum Ausblick Termine. */
  .start {
    --start-max: 1040px;
    position: relative;
    overflow: hidden;
    max-width: none;
    min-height: calc(100dvh - var(--size-bar));
    padding: 0;
  }

  .glow {
    position: absolute;
    inset: 0;
    pointer-events: none;
  }

  .glow span {
    position: absolute;
    border-radius: 50%;
    filter: blur(48px);
    opacity: 0.55;
  }

  .glow span:nth-child(1) {
    width: 340px;
    height: 340px;
    right: -120px;
    top: 220px;
    background: var(--brand-primary);
    opacity: 0.28;
  }

  .glow span:nth-child(2) {
    width: 300px;
    height: 300px;
    right: -40px;
    top: 360px;
    background: var(--bg-accent);
  }

  .glow span:nth-child(3) {
    width: 260px;
    height: 260px;
    left: -160px;
    top: -80px;
    background: var(--bg-brand-subtle);
    opacity: 0.9;
  }

  .inner {
    box-sizing: border-box;
    position: relative;
    display: grid;
    gap: var(--space-10);
    max-width: var(--start-max);
    margin: 0 auto;
    padding: var(--space-8) var(--space-4) var(--space-12);
  }

  .copy {
    display: grid;
    gap: var(--space-5);
    justify-items: start;
    max-width: var(--size-text-max);
  }

  .copy :global(h1),
  .copy :global(p) {
    margin: 0;
  }

  .copy :global(h1) {
    font-family: var(--typography-display-compact-font-family), sans-serif;
    font-size: var(--typography-display-compact-font-size);
    line-height: var(--typography-display-compact-line-height);
    font-weight: var(--typography-display-compact-font-weight);
    letter-spacing: var(--typography-display-compact-letter-spacing);
  }

  .claim {
    font-family: var(--typography-heading-h3-font-family), sans-serif;
    font-size: var(--typography-heading-h3-font-size);
    line-height: var(--typography-heading-h3-line-height);
    font-weight: var(--typography-weight-semibold);
  }

  /* Der große Button der Startseite (`btn-hero` im Entwurf); `Button` selbst hat nur eine Größe. */
  .hero :global(.button) {
    min-height: calc(var(--size-control) + var(--space-2));
    padding: 0 var(--space-6);
    font-size: var(--typography-heading-h3-font-size);
  }

  .art {
    position: relative;
    height: 220px;
  }

  .card {
    position: absolute;
    display: grid;
    grid-template-columns: auto 1fr;
    grid-template-rows: auto auto;
    column-gap: var(--space-3);
    row-gap: var(--space-2);
    align-items: center;
    width: 240px;
    max-width: 100%;
    box-sizing: border-box;
    padding: var(--space-4);
    border: 1px solid var(--border-default);
    border-radius: var(--radius-xl);
    background: var(--bg-surface);
    box-shadow: var(--shadow-glow);
  }

  .card-1 {
    left: 0;
    top: 0;
    transform: rotate(-4deg);
  }

  .card-2 {
    left: 48px;
    top: 76px;
    transform: rotate(3deg);
  }

  .card-3 {
    left: 16px;
    top: 150px;
    transform: rotate(-1deg);
  }

  .dot {
    grid-row: span 2;
    width: var(--space-10);
    height: var(--space-10);
    border-radius: var(--radius-lg);
    background: var(--bg-accent);
  }

  .card-2 .dot {
    background: var(--brand-primary);
  }

  .card-3 .dot {
    background: var(--bg-brand-subtle);
  }

  .line {
    height: 10px;
    border-radius: var(--radius-full);
    background: var(--bg-muted);
  }

  .short {
    width: 60%;
  }

  /* Das Schweben ist reine Dekoration; wer weniger Bewegung wünscht, bekommt stehende Karten. */
  @media (prefers-reduced-motion: no-preference) {
    .card-1 {
      animation: float 7s ease-in-out infinite;
    }

    .card-2 {
      animation: float 9s ease-in-out -2s infinite;
    }

    .card-3 {
      animation: float 8s ease-in-out -4s infinite;
    }
  }

  @keyframes float {
    50% {
      translate: 0 -6px;
    }
  }

  /* 768 px ist breakpoint.tablet, 1280 px breakpoint.desktop; Variablen gelten in Media Queries nicht. */
  @media (min-width: 768px) {
    .inner {
      padding: var(--space-16) var(--space-8);
    }

    .copy :global(h1) {
      font-family: var(--typography-display-font-family), sans-serif;
      font-size: var(--typography-display-font-size);
      line-height: var(--typography-display-line-height);
      font-weight: var(--typography-display-font-weight);
      letter-spacing: var(--typography-display-letter-spacing);
    }

    .art {
      height: 260px;
      max-width: 520px;
    }

    .card {
      width: 300px;
    }

    .card-2 {
      left: 180px;
    }
  }

  @media (min-width: 1280px) {
    .inner {
      grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
      align-items: center;
      min-height: calc(100dvh - var(--size-bar) - var(--space-8));
      padding: var(--space-12) var(--space-12) var(--space-20);
    }
  }
</style>
