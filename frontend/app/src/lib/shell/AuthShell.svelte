<script lang="ts">
  import { onDestroy, onMount, untrack, type Snippet } from "svelte";
  import { initInstance } from "#lib/instance";
  import { t } from "#lib/i18n";
  import { startProfile } from "#lib/profile";
  import { registerServiceWorker } from "#lib/push/register";
  import { initSession, session } from "#lib/session";
  import AppNav from "./AppNav.svelte";
  import EndedView from "./EndedView.svelte";
  import GuestBar from "./GuestBar.svelte";
  import RedirectingView from "./RedirectingView.svelte";

  let { children, pathname = "/" }: { children: Snippet; pathname?: string } = $props();

  // Beim Erzeugen, nicht erst in onMount: Seiten darin rufen Operationen in ihrem eigenen onMount auf, und das läuft vor dem der Hülle.
  onDestroy(initSession());
  initInstance();
  onMount(() => {
    void registerServiceWorker();
  });

  // Jede Seite hat genau ein `main`; ein Anker mit fester Kennung müsste in allen stehen.
  function skipToContent(event: MouseEvent) {
    const main = document.querySelector("main");
    if (!main) return;
    event.preventDefault();
    main.setAttribute("tabindex", "-1");
    main.focus();
  }

  const signedIn = $derived(session.status === "signed-in");

  // Die gespeicherte Sprache gilt ab dem Start auf jedem Gerät; Fehler dabei zeigen nichts (Browsersprache bleibt).
  $effect(() => {
    if (signedIn) untrack(startProfile);
  });
</script>

<a class="skip" href="#main" onclick={skipToContent}>{t("skip-to-content")}</a>

{#if signedIn}
  <AppNav {pathname} />
{:else if session.status === "signed-out"}
  <GuestBar {pathname} />
{/if}

<div class="content" class:framed={signedIn}>
  {#if session.status === "redirecting"}
    <RedirectingView />
  {:else if session.status === "ended"}
    <EndedView />
  {:else}
    {@render children()}
  {/if}
</div>

<style>
  .skip {
    position: absolute;
    top: calc(-1 * var(--size-bar) * 2);
    left: var(--space-3);
    z-index: 60;
    padding: var(--space-2) var(--space-4);
    border-radius: var(--radius-full);
    background: var(--bg-surface);
    font-family: var(--typography-nav-font-family), sans-serif;
    font-weight: var(--typography-nav-font-weight);
  }

  .skip:focus {
    top: var(--space-3);
  }

  /* Die Leiste unten (Handy) liegt über dem Seitenende; Platz dafür bleibt frei. */
  .framed {
    padding-bottom: calc(var(--size-bar) + var(--space-8) + env(safe-area-inset-bottom));
  }

  .framed :global(main) {
    max-width: var(--size-content-max);
    margin: 0 auto;
  }

  /* 768 px ist breakpoint.tablet, 1280 px breakpoint.desktop; Variablen gelten in Media Queries nicht. */
  @media (min-width: 768px) {
    .framed {
      padding-bottom: 0;
      padding-left: var(--size-nav-rail);
    }
  }

  @media (min-width: 1280px) {
    .framed {
      padding-left: calc(var(--size-nav-sidebar) + var(--space-3));
    }
  }
</style>
