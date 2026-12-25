<script lang="ts">
  import { RefreshCw } from "@lucide/svelte";
  import { onMount } from "svelte";
  import Alert from "#lib/components/Alert.svelte";
  import Button from "#lib/components/Button.svelte";
  import Card from "#lib/components/Card.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import { t } from "#lib/i18n";
  import { getTargets, type Targets } from "./api";
  import EmailCard from "./EmailCard.svelte";
  import NotificationPreferences from "./NotificationPreferences.svelte";
  import PushCard from "./PushCard.svelte";

  type Status = "loading" | "ready" | "error";

  let status = $state<Status>("loading");
  let targets = $state<Targets>();

  async function load() {
    // Ein erneutes Laden bei schon bekanntem Stand lässt die Karten stehen.
    if (!targets) status = "loading";
    try {
      targets = await getTargets();
      status = "ready";
    } catch {
      if (!targets) status = "error";
    }
  }

  let emailWrap = $state<HTMLElement>();
  let pushWrap = $state<HTMLElement>();

  // Zeigt die Person auf einen fehlenden Weg, soll die Tastatur dort weitermachen, wo er eingerichtet wird.
  function setup(card: "push" | "email") {
    const wrap = card === "push" ? pushWrap : emailWrap;
    // Hat die Karte kein Bedienelement (etwa „Browser unterstützt kein Push“), bleibt das Scrollen zur Karte.
    (wrap?.querySelector<HTMLElement>("input, button") ?? wrap)?.scrollIntoView({ block: "center" });
    wrap?.querySelector<HTMLElement>("input, button")?.focus();
  }

  onMount(() => void load());
</script>

<section aria-labelledby="notify-heading">
  <h2 id="notify-heading">{t("notify-title")}</h2>
  <p class="intro">{t("notify-intro")}</p>
  {#if status === "error"}
    <Card title={t("notify-title")} level={3}>
      <div class="error">
        <Alert variant="danger">{t("notify-load-error")}</Alert>
        <div>
          <Button variant="secondary" onclick={load}>
            <span class="inline"><Icon icon={RefreshCw} />{t("notify-load-retry")}</span>
          </Button>
        </div>
      </div>
    </Card>
  {:else if status === "loading" || !targets}
    <div class="cards" aria-busy="true">
      <p class="visually-hidden" role="status">{t("notify-loading")}</p>
      <div class="skeleton-card" aria-hidden="true"><span class="bar short"></span><span class="bar"></span></div>
      <div class="skeleton-card" aria-hidden="true"><span class="bar short"></span><span class="bar"></span></div>
    </div>
  {:else}
    <div class="cards">
      <div bind:this={emailWrap}><EmailCard {targets} onchange={(next) => (targets = next)} onoutdated={load} /></div>
      <div bind:this={pushWrap}><PushCard onchange={load} /></div>
      <NotificationPreferences {targets} onsetup={setup} />
    </div>
  {/if}
</section>

<style>
  section {
    margin-top: var(--space-10);
  }

  h2 {
    margin: 0 0 var(--space-2);
    font-family: var(--typography-heading-h2-font-family), sans-serif;
    font-size: var(--typography-heading-h2-font-size);
    line-height: var(--typography-heading-h2-line-height);
    font-weight: var(--typography-heading-h2-font-weight);
  }

  .intro {
    margin: 0 0 var(--space-4);
    color: var(--text-secondary);
  }

  .cards,
  .error {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  .inline {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
  }

  .visually-hidden {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  .skeleton-card {
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    max-width: var(--size-text-max);
    padding: var(--space-4);
    background: var(--bg-surface);
    border: 1px solid var(--border-default);
    border-radius: var(--radius-xl);
  }

  .bar {
    height: var(--size-control);
    background: var(--bg-muted);
    border-radius: var(--radius-lg);
  }

  .bar.short {
    width: 60%;
  }
</style>
