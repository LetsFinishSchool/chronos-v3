<script lang="ts">
  import type { GuestFlow } from "./flow.svelte";
  import { t } from "./i18n";
  import Notice from "./Notice.svelte";

  import { tick } from "svelte";

  let { flow }: { flow: GuestFlow } = $props();

  // Der Knopf verschwindet, sobald der neue Link da ist; der Fokus geht auf das Linkfeld, damit er nicht verloren ist und Hilfstechnik den Link vorliest.
  async function renew() {
    await flow.renewReturnLink();
    if (flow.returnUrl === undefined) return;
    await tick();
    document.getElementById("guest-return-url")?.focus();
  }
</script>

<section class="g-card" aria-labelledby="guest-return-title">
  <h2 id="guest-return-title">{t("guest-return-title")}</h2>
  <p>{t("guest-return-intro")}</p>
  {#if flow.returnUrl !== undefined}
    <label class="g-visually-hidden" for="guest-return-url">{t("guest-return-link-label")}</label>
    <input id="guest-return-url" class="g-control" type="text" readonly value={flow.returnUrl} onfocus={(event) => event.currentTarget.select()} />
    <button type="button" class="g-button g-secondary" onclick={() => flow.copyReturnLink()}>
      {flow.copy === "copied" ? t("guest-return-copied") : t("guest-return-copy")}
    </button>
    <p class="g-visually-hidden" role="status">{flow.copy === "copied" ? t("guest-return-copied") : ""}</p>
    {#if flow.copy === "failed"}
      <Notice variant="danger">{t("guest-return-copy-error")}</Notice>
    {/if}
    <p class="g-hint">{t("guest-return-keep")}</p>
  {:else}
    <p class="g-hint">{t("guest-return-hidden")}</p>
    <button type="button" class="g-button g-secondary" disabled={flow.renewing} aria-busy={flow.renewing ? "true" : undefined} onclick={renew}>
      {flow.renewing ? t("guest-loading") : t("guest-return-new")}
    </button>
    {#if flow.renewFailed}
      <Notice variant="danger">{t("guest-return-new-error")}</Notice>
    {/if}
  {/if}
  <hr />
  <p class="g-hint">{t("guest-privacy")}</p>
</section>
