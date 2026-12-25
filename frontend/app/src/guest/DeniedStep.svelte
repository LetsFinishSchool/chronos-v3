<script lang="ts">
  import { ArrowRight } from "@lucide/svelte";
  import type { GuestFlow, Link } from "./flow.svelte";
  import { t } from "./i18n";
  import Notice from "./Notice.svelte";

  let { flow, link }: { flow: GuestFlow; link: Link } = $props();
</script>

<p class="g-eyebrow">{t("guest-invited")}</p>
<h1 tabindex="-1" data-focus>{link.title}</h1>
<Notice variant="warning">{t("guest-join-denied")}</Notice>
<button type="button" class="g-button g-secondary" onclick={() => flow.continueAsGuest()}>
  <ArrowRight class="g-icon" aria-hidden="true" />{t("guest-choice-guest")}
</button>
