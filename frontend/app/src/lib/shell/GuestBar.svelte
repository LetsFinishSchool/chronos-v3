<script lang="ts">
  import { LogIn } from "@lucide/svelte";
  import Button from "#lib/components/Button.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import { instance } from "#lib/instance";
  import { t } from "#lib/i18n";
  import { handleLoginClick, loginHref } from "#lib/session";
  import Brand from "./Brand.svelte";

  let { pathname = "/" }: { pathname?: string } = $props();
</script>

<header class="bar">
  <a class="brand" href="/"><Brand staging={instance.label === "staging"} /></a>
  <!-- Die Startseite hat den großen Button „Anmelden“ selbst; zwei Links gleichen Namens wären doppelt. -->
  {#if pathname !== "/"}
    <Button variant="secondary" href={loginHref()} onclick={handleLoginClick}>
      <Icon icon={LogIn} />{t("auth-login")}
    </Button>
  {/if}
</header>

<style>
  .bar {
    box-sizing: border-box;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    min-height: var(--size-bar);
    padding: var(--space-2) var(--space-4);
  }

  .brand {
    border-radius: var(--radius-md);
  }

  /* 768 px ist breakpoint.tablet, 1280 px breakpoint.desktop; Variablen gelten in Media Queries nicht. */
  @media (min-width: 768px) {
    .bar {
      padding: var(--space-3) var(--space-8);
    }
  }

  @media (min-width: 1280px) {
    .bar {
      padding: var(--space-4) var(--space-12);
    }
  }
</style>
