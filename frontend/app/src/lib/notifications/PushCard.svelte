<script lang="ts">
  import { CircleCheck, RefreshCw, Trash2 } from "@lucide/svelte";
  import { onMount, tick } from "svelte";
  import Alert from "#lib/components/Alert.svelte";
  import Badge from "#lib/components/Badge.svelte";
  import Button from "#lib/components/Button.svelte";
  import Card from "#lib/components/Card.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import { t } from "#lib/i18n";
  import type { MessageKey } from "#lib/message-keys";
  import { detectPush, enablePush, type PushState } from "./push";
  import PushRemoveDialog from "./PushRemoveDialog.svelte";

  type Props = {
    /** Das Gerät wurde eingerichtet oder entfernt; die Zahl der Abos hat sich geändert. */
    onchange?: () => void;
  };

  let { onchange }: Props = $props();

  type View = { kind: "detecting" } | { kind: "detect-failed" } | PushState;
  type Notice = { variant: "success" | "warning" | "danger"; key: MessageKey; closable: boolean };

  const id = $props.id();
  const enableId = `${id}-enable`;
  const removeId = `${id}-remove`;
  const reloadId = `${id}-reload`;

  let view = $state<View>({ kind: "detecting" });
  let enabling = $state(false);
  let notice = $state<Notice>();
  let removeOpen = $state(false);

  async function detect() {
    view = { kind: "detecting" };
    try {
      view = await detectPush();
    } catch {
      view = { kind: "detect-failed" };
    }
  }

  async function focus(elementId: string) {
    await tick();
    document.getElementById(elementId)?.focus();
  }

  async function enable() {
    if (enabling) return;
    enabling = true;
    notice = undefined;
    const result = await enablePush();
    enabling = false;
    if (result.kind === "enabled") {
      view = { kind: "active", subscriptionId: result.subscriptionId };
      onchange?.();
      return focus(removeId);
    }
    if (result.kind === "denied") {
      view = { kind: "denied" };
      // Der Aktivieren-Button ist verschwunden; die Tastatur soll beim nächsten Bedienelement weitermachen.
      return focus(reloadId);
    } else if (result.kind === "limit-reached") notice = { variant: "warning", key: "notify-push-error-limit", closable: false };
    else if (result.kind === "failed") notice = { variant: "danger", key: "notify-push-error", closable: false };
    // Der gesperrte Button hat den Fokus verloren; er kehrt zurück, solange es ihn noch gibt.
    await focus(enableId);
  }

  async function removed() {
    view = { kind: "off" };
    onchange?.();
    notice = { variant: "success", key: "notify-push-removed", closable: true };
    await focus(enableId);
  }

  onMount(() => void detect());

  // Ein Fehler ersetzt den Status (Wireframe S312); die Erfolgsmeldung steht über ihm.
  const showStatus = $derived(notice === undefined || notice.variant === "success");
</script>

<Card title={t("notify-push-title")}>
  {#if view.kind === "detecting"}
    <div class="stack" aria-busy="true">
      <p class="visually-hidden" role="status">{t("notify-loading")}</p>
      <div class="skeleton" aria-hidden="true"><span class="bar short"></span><span class="bar"></span></div>
    </div>
  {:else}
    <div class="stack">
      <p class="intro">{t("notify-push-intro")}</p>
      {#if view.kind === "unsupported"}
        <Alert variant="info">{t("notify-push-unsupported")}</Alert>
      {:else if view.kind === "ios-install"}
        <Alert variant="info">{t("notify-push-ios-install")}</Alert>
      {:else if view.kind === "detect-failed"}
        <Alert variant="info">{t("notify-push-error-detect")}</Alert>
        <div>
          <Button variant="secondary" onclick={detect}>
            <span class="inline"><Icon icon={RefreshCw} />{t("notify-push-retry")}</span>
          </Button>
        </div>
      {:else if view.kind === "denied"}
        <Alert variant="warning">{t("notify-push-denied")}</Alert>
        <div>
          <Button variant="secondary" id={reloadId} onclick={() => location.reload()}>
            <span class="inline"><Icon icon={RefreshCw} />{t("notify-push-reload")}</span>
          </Button>
        </div>
      {:else}
        {#if showStatus}
          <div class="status" aria-live="polite">
            {#if view.kind === "active"}
              <Badge variant="success" icon={CircleCheck}>{t("notify-push-badge-on")}</Badge>
              <p>{t("notify-push-on")}</p>
            {:else}
              <Badge>{t("notify-push-badge-off")}</Badge>
              <p>{t("notify-push-off")}</p>
            {/if}
          </div>
        {/if}
        {#if notice}
          <Alert variant={notice.variant} onclose={notice.closable ? () => (notice = undefined) : undefined}>{t(notice.key)}</Alert>
        {/if}
        <div>
          {#if view.kind === "active"}
            <Button variant="secondary" id={removeId} onclick={() => (removeOpen = true)}>
              <span class="inline"><Icon icon={Trash2} />{t("notify-push-remove")}</span>
            </Button>
          {:else}
            <Button id={enableId} loading={enabling} onclick={enable}>{enabling ? t("button-loading") : t("notify-push-enable")}</Button>
          {/if}
        </div>
      {/if}
    </div>
  {/if}
</Card>

{#if view.kind === "active"}
  <PushRemoveDialog bind:open={removeOpen} subscriptionId={view.subscriptionId} onremoved={removed} />
{/if}

<style>
  .stack {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  p {
    margin: 0;
  }

  .intro,
  .status p {
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
  }

  .status {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-2);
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

  .skeleton {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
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
