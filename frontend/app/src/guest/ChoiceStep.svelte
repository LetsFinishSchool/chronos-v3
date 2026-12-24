<script lang="ts">
  import type { GuestFlow, Link } from "./flow.svelte";
  import { t } from "./i18n";

  let { flow, link }: { flow: GuestFlow; link: Link } = $props();
</script>

<p class="g-eyebrow">{t("guest-invited")}</p>
<h1 tabindex="-1" data-focus>{link.title}</h1>
<p>{t("guest-choice-intro")}</p>
<p class="g-hint" id="guest-choice-hint">{t("guest-choice-guest-hint")}</p>
<button type="button" class="g-button" aria-describedby="guest-choice-hint" onclick={() => flow.continueAsGuest()}>
  {t("guest-choice-guest")}
</button>
