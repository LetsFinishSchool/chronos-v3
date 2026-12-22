<script lang="ts">
  import { Calendar, ChevronRight, CircleUser, LogOut, Users, type LucideIcon } from "@lucide/svelte";
  import { tick } from "svelte";
  import Icon from "#lib/components/Icon.svelte";
  import { instance } from "#lib/instance";
  import { t } from "#lib/i18n";
  import type { MessageKey } from "#lib/message-keys";
  import { profile } from "#lib/profile";
  import { startLogout } from "#lib/session";
  import Brand from "./Brand.svelte";

  // `alsoAt`: weitere genaue Adressen, unter denen der Bereich aktiv ist.
  type Area = { href: string; label: MessageKey; icon: LucideIcon; group: "plan" | "together"; alsoAt?: string[] };
  // Nur vorhandene Bereiche. Ein neuer Bereich trägt sich hier ein; ab dem fünften Ziel braucht die Leiste „Mehr“ (siehe Entwurf).
  const areas: Area[] = [
    // Die Startseite zeigt bis zur Umstellung auf die Terminliste (#272) die Übersicht der Termine.
    { href: "/termine", label: "nav-appointments", icon: Calendar, group: "plan", alsoAt: ["/"] },
    { href: "/teams", label: "nav-teams", icon: Users, group: "together" },
  ];

  // Der Pfad kommt von außen, damit die Navigation auch ohne SvelteKit läuft (Vorschau-Build).
  let { pathname }: { pathname: string } = $props();

  type Place = "header" | "rail" | "side";

  const id = $props.id();
  const menuId = `${id}-account`;

  let open = $state<Place>();
  let triggers: Partial<Record<Place, HTMLElement>> = {};
  let menu = $state<HTMLElement>();

  const staging = $derived(instance.label === "staging");
  const accountName = $derived(profile.displayName?.trim() || undefined);
  const profileCurrent = $derived(pathname === "/profil");

  function isCurrent({ href, alsoAt = [] }: Area): boolean {
    return alsoAt.includes(pathname) || pathname === href || pathname.startsWith(`${href}/`);
  }

  function close(returnFocus: boolean) {
    const place = open;
    open = undefined;
    if (returnFocus && place) triggers[place]?.focus();
  }

  async function toggle(place: Place) {
    if (open === place) return close(false);
    open = place;
    await tick();
    menu?.querySelector<HTMLElement>("button, a")?.focus();
  }

  function trigger(node: HTMLElement, place: Place) {
    triggers[place] = node;
  }
</script>

<svelte:window
  onclick={(event) => {
    if (open && !(event.target as Element).closest("[data-account-trigger], [data-account-menu]")) close(false);
  }}
  onkeydown={(event) => {
    if (open && event.key === "Escape") close(true);
  }}
/>

{#snippet accountMenu(place: Place)}
  {#if open === place}
    <div id={menuId} class="menu"
      class:menu-header={place === "header"}
      class:menu-rail={place === "rail"}
      class:menu-side={place === "side"}
      data-account-menu bind:this={menu}>
      <p class="menu-title">{t("auth-menu")}</p>
      {#if accountName}
        <p class="menu-name" title={accountName}>{accountName}</p>
      {/if}
      <a class="menu-item" href="/profil" aria-current={profileCurrent ? "page" : undefined} onclick={() => close(false)}>
        <Icon icon={CircleUser} size="lg" /><span>{t("nav-profile")}</span>
      </a>
      <form method="post" action="/auth/logout" onsubmit={startLogout}>
        <button type="submit" class="menu-item"><Icon icon={LogOut} size="lg" /><span>{t("auth-logout")}</span></button>
      </form>
    </div>
  {/if}
{/snippet}

<header class="topbar">
  <a class="brand" href="/"><Brand {staging} /></a>
  <button
    use:trigger={"header"}
    type="button"
    class="icon-trigger"
    data-account-trigger
    aria-expanded={open === "header"}
    aria-controls={open === "header" ? menuId : undefined}
    onclick={() => toggle("header")}
  >
    <Icon icon={CircleUser} size="lg" /><span class="sr-only">{t("auth-menu")}</span>
  </button>
  {@render accountMenu("header")}
</header>

<nav class="side" aria-label={t("nav-main")}>
  <a class="brand side-brand" href="/"><Brand {staging} /></a>
  {#each ["plan", "together"] as const as group (group)}
    <p class="group-label" id="{id}-{group}">{t(group === "plan" ? "nav-group-plan" : "nav-group-together")}</p>
    <ul aria-labelledby="{id}-{group}">
      {#each areas.filter((area) => area.group === group) as area (area.href)}
        <li>
          <a class="side-item" href={area.href} aria-current={isCurrent(area) ? "page" : undefined}>
            <Icon icon={area.icon} size="lg" /><span>{t(area.label)}</span>
          </a>
        </li>
      {/each}
    </ul>
  {/each}
  <div class="side-end">
    <button
      use:trigger={"side"}
      type="button"
      class="account"
      data-account-trigger
      aria-expanded={open === "side"}
      aria-controls={open === "side" ? menuId : undefined}
      onclick={() => toggle("side")}
    >
      <Icon icon={CircleUser} size="lg" />
      <span>{t("auth-menu")}</span>
      <Icon icon={ChevronRight} size="sm" />
    </button>
    {@render accountMenu("side")}
  </div>
</nav>

<nav class="bar" aria-label={t("nav-main")}>
  <a class="rail-mark" href="/"><Brand variant="mark" {staging} /></a>
  <ul>
    {#each areas as area (area.href)}
      <li>
        <a class="bar-item" href={area.href} aria-current={isCurrent(area) ? "page" : undefined}>
          <span class="bar-pill"><Icon icon={area.icon} size="lg" /></span>
          <span class="bar-label">{t(area.label)}</span>
        </a>
      </li>
    {/each}
  </ul>
  <button
    use:trigger={"rail"}
    type="button"
    class="rail-account"
    data-account-trigger
    aria-expanded={open === "rail"}
    aria-controls={open === "rail" ? menuId : undefined}
    onclick={() => toggle("rail")}
  >
    <Icon icon={CircleUser} size="lg" /><span class="bar-label">{t("auth-menu")}</span>
  </button>
  {@render accountMenu("rail")}
</nav>

<style>
  .sr-only {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  p {
    margin: 0;
  }

  .brand,
  .rail-mark {
    display: inline-flex;
    border-radius: var(--radius-md);
  }

  .topbar {
    position: sticky;
    top: 0;
    z-index: 20;
    box-sizing: border-box;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    min-height: var(--size-bar);
    padding: var(--space-2) var(--space-4);
    background: var(--bg-page);
  }

  .icon-trigger,
  .account,
  .rail-account,
  .menu-item {
    border: 0;
    background: transparent;
    font-family: inherit;
    cursor: pointer;
  }

  .icon-trigger {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: var(--size-control);
    height: var(--size-control);
    padding: 0;
    border-radius: var(--radius-full);
    color: var(--text-brand);
  }

  .icon-trigger:hover,
  .icon-trigger[aria-expanded="true"] {
    background: var(--bg-muted);
  }

  .bar {
    position: fixed;
    left: var(--space-2);
    right: var(--space-2);
    bottom: calc(var(--space-2) + env(safe-area-inset-bottom));
    z-index: 30;
    box-sizing: border-box;
    max-width: 480px;
    height: var(--size-bar);
    margin: 0 auto;
    padding: 0 var(--space-1);
    border: 1px solid var(--border-default);
    border-radius: var(--radius-2xl);
    background: var(--bg-surface);
    box-shadow: var(--shadow-glow);
  }

  .bar ul {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    height: 100%;
  }

  .bar li {
    min-width: 0;
  }

  .rail-mark,
  .rail-account {
    display: none;
  }

  .bar-item {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: calc(var(--space-1) / 2);
    height: 100%;
    border-radius: var(--radius-xl);
    color: var(--text-secondary);
    text-decoration: none;
  }

  .bar-pill {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 56px;
    height: 30px;
    border-radius: var(--radius-full);
  }

  .bar-label {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-family: var(--typography-nav-compact-font-family), sans-serif;
    font-size: var(--typography-nav-compact-font-size);
    line-height: var(--typography-nav-compact-line-height);
    font-weight: var(--typography-nav-compact-font-weight);
    letter-spacing: var(--typography-nav-compact-letter-spacing);
  }

  /* Der aktive Punkt zeigt Fläche, Rahmen und fette Schrift, nicht nur eine Farbe. */
  .bar-item[aria-current="page"] {
    color: var(--text-primary);
  }

  .bar-item[aria-current="page"] .bar-pill {
    background: var(--bg-brand-subtle);
    color: var(--text-brand);
    box-shadow: inset 0 0 0 2px var(--border-nav-active);
  }

  .bar-item[aria-current="page"] .bar-label {
    font-weight: var(--typography-weight-extrabold);
  }

  .side {
    display: none;
  }

  .menu {
    position: fixed;
    z-index: 40;
    box-sizing: border-box;
    width: min(260px, calc(100vw - 2 * var(--space-3)));
    padding: var(--space-3);
    border: 1px solid var(--border-default);
    border-radius: var(--radius-xl);
    background: var(--bg-surface);
    box-shadow: var(--shadow-lg);
  }

  .menu-header {
    top: calc(var(--size-bar) + var(--space-1));
    right: var(--space-3);
  }

  .menu-title {
    padding: var(--space-1) var(--space-3) 0;
    color: var(--text-secondary);
    font-family: var(--typography-nav-compact-font-family), sans-serif;
    font-size: var(--typography-body-s-semibold-font-size);
    font-weight: var(--typography-weight-extrabold);
  }

  .menu-name {
    overflow: hidden;
    padding: 0 var(--space-3) var(--space-2);
    color: var(--text-primary);
    font-size: var(--typography-body-m-semibold-font-size);
    font-weight: var(--typography-weight-bold);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .menu form {
    margin: 0;
  }

  .menu-item {
    box-sizing: border-box;
    display: flex;
    text-decoration: none;
    align-items: center;
    gap: var(--space-3);
    width: 100%;
    min-height: var(--size-control);
    padding: 0 var(--space-3);
    border-radius: var(--radius-lg);
    color: var(--text-primary);
    font-size: var(--typography-nav-font-size);
    font-weight: var(--typography-nav-font-weight);
    text-align: left;
  }

  .menu-item :global(svg) {
    color: var(--text-brand);
  }

  .menu-item:hover,
  .menu-item[aria-current="page"] {
    background: var(--bg-muted);
  }

  .menu-item[aria-current="page"] {
    box-shadow: inset 0 0 0 2px var(--border-nav-active);
    font-weight: var(--typography-weight-extrabold);
  }

  a:focus-visible,
  button:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }

  @media (prefers-reduced-motion: no-preference) {
    .menu {
      animation: menu-in var(--motion-duration-medium) var(--motion-easing-soft);
    }
  }

  @keyframes menu-in {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }

  /* 768 px ist breakpoint.tablet, 1280 px breakpoint.desktop; Variablen gelten in Media Queries nicht. */
  @media (min-width: 768px) {
    .topbar {
      display: none;
    }

    .bar {
      top: 0;
      left: 0;
      right: auto;
      bottom: 0;
      display: flex;
      flex-direction: column;
      align-items: center;
      gap: var(--space-6);
      width: var(--size-nav-rail);
      max-width: none;
      height: auto;
      margin: 0;
      padding: var(--space-4) var(--space-2);
      border: 0;
      border-right: 1px solid var(--border-default);
      border-radius: 0;
      box-shadow: none;
    }

    .bar ul {
      display: flex;
      flex-direction: column;
      gap: var(--space-2);
      height: auto;
      width: 100%;
    }

    .bar-item {
      height: 64px;
    }

    .rail-mark {
      display: flex;
      justify-content: center;
      width: 100%;
    }

    .rail-account {
      display: flex;
      flex-direction: column;
      align-items: center;
      justify-content: center;
      gap: calc(var(--space-1) / 2);
      margin-top: auto;
      width: 100%;
      min-height: 64px;
      padding: 0;
      border-radius: var(--radius-xl);
      color: var(--text-secondary);
    }

    .rail-account[aria-expanded="true"] {
      background: var(--bg-muted);
      color: var(--text-primary);
    }

    .menu-rail {
      left: calc(var(--size-nav-rail) + var(--space-3));
      bottom: var(--space-4);
    }
  }

  @media (min-width: 1280px) {
    .bar {
      display: none;
    }

    .side {
      position: fixed;
      top: var(--space-3);
      bottom: var(--space-3);
      left: var(--space-3);
      z-index: 30;
      box-sizing: border-box;
      display: flex;
      flex-direction: column;
      gap: var(--space-1);
      width: var(--size-nav-sidebar);
      padding: var(--space-6) var(--space-4) var(--space-4);
      border: 1px solid var(--border-default);
      border-radius: var(--radius-2xl);
      background: var(--bg-surface);
      box-shadow: var(--shadow-glow);
    }

    .side-brand {
      align-self: flex-start;
      margin: 0 var(--space-2) var(--space-6);
    }

    .group-label {
      margin: var(--space-4) var(--space-3) var(--space-1);
      color: var(--text-secondary);
      font-family: var(--typography-nav-compact-font-family), sans-serif;
      font-size: var(--typography-nav-compact-font-size);
      line-height: var(--typography-nav-compact-line-height);
      font-weight: var(--typography-weight-extrabold);
      letter-spacing: var(--typography-tracking-caps);
      text-transform: uppercase;
    }

    .side ul {
      display: grid;
      gap: var(--space-1);
    }

    .side-item {
      display: flex;
      align-items: center;
      gap: var(--space-3);
      min-height: var(--size-control);
      padding: 0 var(--space-3);
      border-radius: var(--radius-full);
      color: var(--text-secondary);
      text-decoration: none;
      font-family: var(--typography-nav-font-family), sans-serif;
      font-size: var(--typography-nav-font-size);
      line-height: var(--typography-nav-line-height);
      font-weight: var(--typography-nav-font-weight);
    }

    .side-item:hover {
      background: var(--bg-muted);
      color: var(--text-primary);
    }

    .side-item[aria-current="page"] {
      background: var(--bg-brand-subtle);
      color: var(--text-primary);
      font-weight: var(--typography-weight-extrabold);
      box-shadow: inset 0 0 0 2px var(--border-nav-active);
    }

    .side-item[aria-current="page"] :global(svg) {
      color: var(--text-brand);
    }

    .side-end {
      margin-top: auto;
      padding-top: var(--space-4);
      border-top: 1px solid var(--border-default);
    }

    .account {
      box-sizing: border-box;
      display: flex;
      align-items: center;
      gap: var(--space-3);
      width: 100%;
      min-height: 56px;
      padding: 0 var(--space-3);
      border-radius: var(--radius-xl);
      background: var(--bg-muted);
      color: var(--text-primary);
      font-size: var(--typography-nav-font-size);
      font-weight: var(--typography-weight-bold);
      text-align: left;
    }

    .account span {
      flex: 1;
    }

    .account :global(svg:first-child) {
      color: var(--text-brand);
    }

    .account[aria-expanded="true"] :global(svg:last-child) {
      transform: rotate(-90deg);
    }

    .menu-side {
      left: calc(var(--size-nav-sidebar) + var(--space-6));
      bottom: var(--space-4);
    }
  }
</style>
