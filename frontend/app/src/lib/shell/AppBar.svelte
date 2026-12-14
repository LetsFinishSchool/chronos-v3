<script lang="ts">
  import { CircleUser } from "@lucide/svelte";
  import Icon from "#lib/components/Icon.svelte";
  import { t } from "#lib/i18n";
  import { startLogout } from "#lib/session";

  const menuId = $props.id();

  let open = $state(false);
  let account: HTMLElement;
  let trigger: HTMLButtonElement;

  function close(returnFocus: boolean) {
    open = false;
    if (returnFocus) trigger.focus();
  }
</script>

<svelte:window
  onclick={(event) => {
    if (open && !account.contains(event.target as Node)) close(false);
  }}
/>

<header class="bar">
  <div class="brand">
    <span class="app-icon" aria-hidden="true"></span>
    <span class="name">{t("app-name")}</span>
  </div>
  <div class="account" bind:this={account} onkeydown={(event) => open && event.key === "Escape" && close(true)} role="presentation">
    <button bind:this={trigger} type="button" class="trigger" aria-expanded={open} aria-controls={menuId} onclick={() => (open = !open)}>
      <Icon icon={CircleUser} size="lg" />
      <span class="label">{t("auth-menu")}</span>
    </button>
    {#if open}
      <div id={menuId} class="menu">
        <form method="post" action="/auth/logout" onsubmit={startLogout}>
          <button type="submit" class="item">{t("auth-logout")}</button>
        </form>
      </div>
    {/if}
  </div>
</header>

<style>
  .bar {
    box-sizing: border-box;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    height: var(--space-12);
    padding: 0 var(--space-4);
    background: var(--bg-surface);
    border-bottom: 1px solid var(--border-default);
  }

  .brand {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-width: 0;
    font-family: var(--typography-nav-font-family), sans-serif;
    font-size: var(--typography-body-m-semibold-font-size);
    line-height: var(--typography-body-m-semibold-line-height);
    font-weight: var(--typography-body-m-semibold-font-weight);
  }

  /* Platzhalter, bis es ein Logo gibt (Wireframe S29). */
  .app-icon {
    flex: none;
    width: var(--size-icon-lg);
    height: var(--size-icon-lg);
    box-sizing: border-box;
    border: 1px dashed var(--border-control);
    border-radius: var(--radius-md);
  }

  .account {
    position: relative;
  }

  .trigger {
    box-sizing: border-box;
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-height: var(--space-10);
    min-width: var(--space-10);
    justify-content: center;
    padding: 0 var(--space-2);
    border: 1px solid var(--border-brand);
    border-radius: var(--radius-md);
    background: var(--bg-surface);
    color: var(--text-brand);
    font-family: var(--typography-nav-font-family), sans-serif;
    font-size: var(--typography-body-m-semibold-font-size);
    line-height: var(--typography-body-m-semibold-line-height);
    font-weight: var(--typography-body-m-semibold-font-weight);
    cursor: pointer;
  }

  /* Unter dem Tablet-Breakpoint bleibt nur das Symbol; der Name „Konto“ bleibt für Hilfstechnik. */
  .label {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  .menu {
    position: absolute;
    top: calc(100% + var(--space-1));
    right: 0;
    z-index: 1;
    box-sizing: border-box;
    width: 160px;
    padding: var(--space-1);
    border: 1px solid var(--border-brand);
    border-radius: var(--radius-md);
    background: var(--bg-surface);
    box-shadow: var(--shadow-md);
  }

  form {
    margin: 0;
  }

  .item {
    box-sizing: border-box;
    width: 100%;
    min-height: var(--space-10);
    padding: var(--space-2) var(--space-3);
    border: 0;
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--text-primary);
    font-family: inherit;
    font-size: var(--typography-body-m-regular-font-size);
    line-height: var(--typography-body-m-regular-line-height);
    text-align: left;
    cursor: pointer;
  }

  .trigger:focus-visible,
  .item:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }

  /* 768 px ist breakpoint.tablet, 1280 px breakpoint.desktop; Variablen gelten in Media Queries nicht. */
  @media (min-width: 768px) {
    .bar {
      padding: 0 var(--space-8);
    }

    .trigger {
      padding: 0 var(--space-4);
    }

    .label {
      position: static;
      width: auto;
      height: auto;
      overflow: visible;
      clip-path: none;
    }
  }

  @media (min-width: 1280px) {
    .bar {
      padding: 0 var(--space-12);
    }
  }
</style>
