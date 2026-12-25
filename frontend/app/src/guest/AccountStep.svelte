<script lang="ts">
  import { Check } from "@lucide/svelte";
  import type { GuestFlow, Link } from "./flow.svelte";
  import { t } from "./i18n";
  import Notice from "./Notice.svelte";

  let { flow, link, accountName }: { flow: GuestFlow; link: Link; accountName: string | null } = $props();
</script>

<p class="g-eyebrow">{t("guest-invited")}</p>
<h1 tabindex="-1" data-focus>{link.title}</h1>
<p>{t("guest-choice-intro")}</p>
{#if accountName !== null}
  <p class="g-hint">{t("guest-join-signed-in-as", { name: accountName })}</p>
{/if}
{#if flow.joinFailed}
  <Notice variant="danger">{t("guest-save-error")}</Notice>
{/if}
<button type="button" class="g-button" disabled={flow.joining} aria-busy={flow.joining ? "true" : undefined} onclick={() => void flow.joinTeam()}>
  {#if flow.joining}
    {t("guest-loading")}
  {:else}
    <Check class="g-icon" aria-hidden="true" />{t("guest-join-submit")}
  {/if}
</button>
