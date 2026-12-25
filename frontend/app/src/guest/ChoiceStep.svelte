<script lang="ts">
  import { ArrowRight, CircleUser } from "@lucide/svelte";
  import type { GuestFlow, Link } from "./flow.svelte";
  import { t } from "./i18n";

  let { flow, link }: { flow: GuestFlow; link: Link } = $props();
</script>

<p class="g-eyebrow">{t("guest-invited")}</p>
<h1 tabindex="-1" data-focus>{link.title}</h1>
<p>{t("guest-choice-intro")}</p>
<!-- Beide Wege sind gleich nah (Wireframe S52): kein Weg ist verdeckt oder weiter unten. Nach „Mit Konto beitreten“ sind beide gesperrt, bis der Browser zur Anmeldung wechselt. -->
<div class="g-card">
  <p class="g-hint" id="guest-choice-account-hint">{t("guest-join-account-hint", { title: link.title })}</p>
  <button type="button" class="g-button g-flush" aria-describedby="guest-choice-account-hint" disabled={flow.leaving} onclick={() => flow.continueWithAccount()}>
    <CircleUser class="g-icon" aria-hidden="true" />{t("guest-join-account")}
  </button>
</div>
<div class="g-card">
  <p class="g-hint" id="guest-choice-hint">{t("guest-choice-guest-hint")}</p>
  <button type="button" class="g-button g-secondary g-flush" aria-describedby="guest-choice-hint" disabled={flow.leaving} onclick={() => flow.continueAsGuest()}>
    <ArrowRight class="g-icon" aria-hidden="true" />{t("guest-choice-guest")}
  </button>
</div>
