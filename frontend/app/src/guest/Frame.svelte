<script lang="ts">
  import type { Snippet } from "svelte";
  import { t } from "./i18n";

  let { children }: { children: Snippet } = $props();
</script>

<header class="g-head">
  <picture>
    <source srcset="/logo-dunkel.svg" media="(prefers-color-scheme: dark)" />
    <img class="g-logo" src="/logo-hell.svg" alt={t("guest-brand")} width="115" height="32" />
  </picture>
</header>
<main class="g-main">{@render children()}</main>
