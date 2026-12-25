<script lang="ts">
  import { CircleCheck, RefreshCw, TriangleAlert } from "@lucide/svelte";
  import { onMount, tick } from "svelte";
  import Alert from "#lib/components/Alert.svelte";
  import Button from "#lib/components/Button.svelte";
  import Card from "#lib/components/Card.svelte";
  import Checkbox from "#lib/components/Checkbox.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import { t } from "#lib/i18n";
  import type { MessageKey } from "#lib/message-keys";
  import type { Targets } from "./api";
  import { kindText, listPreferences, noChannelOn, setPreference, type Channel, type EventPreference } from "./preferences";

  type Props = {
    targets: Targets;
    /** Springt zur Karte des fehlenden Wegs; fehlen beide, zur ersten (E-Mail). */
    onsetup: (target: "push" | "email") => void;
  };

  let { targets, onsetup }: Props = $props();

  type Status = "loading" | "ready" | "error";

  const CHANNELS: { channel: Channel; label: MessageKey }[] = [
    { channel: "push", label: "notify-pref-push" },
    { channel: "email", label: "notify-pref-email" },
  ];

  let status = $state<Status>("loading");
  let preferences = $state<EventPreference[]>([]);
  let saving = $state(new Set<string>());
  let saved = $state(false);
  let failed = $state<string>();
  let list = $state<HTMLElement>();

  const cell = (event: string, channel: Channel) => `${event}|${channel}`;

  // „Bestätigt“ ist die Voraussetzung für E-Mail: Eine nur eingegebene Adresse bekommt keine Meldung.
  const pushMissing = $derived(targets.pushCount === 0);
  const emailMissing = $derived(targets.email === null || !targets.emailConfirmed);
  const missing = $derived<MessageKey | undefined>(
    pushMissing && emailMissing ? "notify-pref-both-missing" : pushMissing ? "notify-pref-push-missing" : emailMissing ? "notify-pref-email-missing" : undefined,
  );

  async function load() {
    status = "loading";
    try {
      preferences = await listPreferences();
      status = "ready";
    } catch {
      status = "error";
    }
  }

  async function change(event: string, channel: Channel, enabled: boolean) {
    const key = cell(event, channel);
    const entry = preferences.find((p) => p.event === event);
    if (!entry) return;
    saved = false;
    failed = undefined;
    entry[channel] = enabled;
    saving = new Set(saving).add(key);
    const result = await setPreference(event, channel, enabled);
    saving = new Set([...saving].filter((k) => k !== key));
    if (result.kind === "failed") {
      entry[channel] = !enabled;
      failed = key;
    } else if (saving.size === 0 && failed === undefined) {
      saved = true;
    }
    // Das gesperrte Kästchen hat den Fokus verloren; er kehrt zurück, damit Tastaturbedienung nicht von vorn beginnt.
    // Hat die Person inzwischen ein anderes Element erreicht, bleibt der Fokus dort.
    await tick();
    const input = list?.querySelector<HTMLElement>(`[data-cell="${CSS.escape(key)}"] input`);
    if (input && (document.activeElement === document.body || document.activeElement === input)) input.focus();
  }

  onMount(() => void load());
</script>

<Card title={t("notify-pref-title")}>
  <div class="stack" aria-busy={status === "loading" || saving.size > 0}>
    {#if status === "error"}
      <Alert variant="danger">{t("notify-pref-load-error")}</Alert>
      <div>
        <Button variant="secondary" onclick={load}>
          <span class="inline"><Icon icon={RefreshCw} />{t("notify-pref-retry")}</span>
        </Button>
      </div>
    {:else if status === "loading"}
      <p class="visually-hidden" role="status">{t("notify-pref-loading")}</p>
      <div class="skeleton" aria-hidden="true">
        <span class="bar"></span><span class="bar"></span><span class="bar"></span>
      </div>
    {:else}
      <p class="intro">{t("notify-pref-intro")}</p>
      {#if missing}
        <Alert variant="info">{t(missing)}</Alert>
        <div>
          <button type="button" class="link" onclick={() => onsetup(emailMissing ? "email" : "push")}>{t("notify-pref-setup")}</button>
        </div>
      {/if}
      <div class="feedback">
        {#if saving.size > 0}
          <p class="state" role="status">{t("notify-pref-saving")}</p>
        {:else if saved}
          <p class="state saved" role="status"><Icon icon={CircleCheck} size="sm" />{t("notify-pref-saved")}</p>
        {/if}
      </div>
      {#if failed}
        <Alert variant="danger">{t("notify-pref-error")}</Alert>
      {/if}
      {#if preferences.length === 0}
        <p class="intro">{t("notify-pref-empty")}</p>
      {:else}
        <div class="matrix" bind:this={list}>
          <div class="head" aria-hidden="true">
            {#each CHANNELS as { channel, label } (channel)}
              <span>{t(label)}</span>
            {/each}
          </div>
          <ul>
            {#each preferences as preference (preference.event)}
              {@const kind = kindText(preference.event)}
              <li>
                <div class="kind">
                  <span class="name">{kind.label}</span>
                  {#if kind.hint}<span class="hint">{kind.hint}</span>{/if}
                </div>
                <div class="channels">
                  {#each CHANNELS as { channel, label } (channel)}
                    {@const key = cell(preference.event, channel)}
                    <div class="cell" data-cell={key}>
                      <Checkbox
                        label={t(label)}
                        aria-label={t("notify-pref-checkbox", { channel: t(label), kind: kind.label })}
                        checked={preference[channel]}
                        invalid={failed === key}
                        disabled={saving.has(key)}
                        onchange={(e) => change(preference.event, channel, e.currentTarget.checked)}
                      />
                    </div>
                  {/each}
                </div>
                <div class="warn" aria-live="polite">
                  {#if noChannelOn(preference)}
                    <p><Icon icon={TriangleAlert} size="sm" />{t("notify-pref-none")}</p>
                  {/if}
                </div>
              </li>
            {/each}
          </ul>
        </div>
      {/if}
    {/if}
  </div>
</Card>

<style>
  .stack {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .intro {
    margin: 0;
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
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

  .link {
    padding: 0;
    border: 0;
    background: none;
    color: var(--text-brand);
    font: inherit;
    text-decoration: underline;
    cursor: pointer;
  }

  .link:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }

  .feedback:empty {
    display: none;
  }

  .state {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin: 0;
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
  }

  .saved {
    color: var(--text-success);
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

  .matrix {
    container-type: inline-size;
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-3) 0;
    border-top: 1px solid var(--border-default);
  }

  li:first-child {
    border-top: 0;
  }

  .head {
    display: none;
  }

  /* Ohne Beschriftung steht der Ereignisname da; er ist ein langes Wort ohne Umbruchstelle. */
  .kind {
    display: flex;
    flex-direction: column;
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .name {
    color: var(--text-primary);
    font-size: var(--typography-body-m-semibold-font-size);
    line-height: var(--typography-body-m-semibold-line-height);
    font-weight: var(--typography-body-m-semibold-font-weight);
  }

  .hint {
    color: var(--text-secondary);
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
  }

  .channels {
    display: flex;
    flex-direction: column;
  }

  /* Die ganze Zeile ist die Fläche zum Antippen (QA-005): Das Etikett füllt die Breite und hat Mindesthöhe. */
  .cell :global(.choice) {
    max-width: none;
  }

  .cell :global(.choice .row) {
    align-items: center;
  }

  .cell :global(.choice label) {
    display: flex;
    flex: 1;
    align-items: center;
    min-height: var(--size-control);
    padding-top: 0;
  }

  .warn p {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin: 0;
    color: var(--text-warning);
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
  }

  .warn:empty {
    display: none;
  }

  @container (min-width: 480px) {
    .head,
    li {
      display: grid;
      grid-template-columns: 1fr repeat(2, calc(var(--space-6) * 4));
      align-items: center;
      column-gap: var(--space-2);
    }

    .head {
      padding-bottom: var(--space-2);
      color: var(--text-secondary);
      font-size: var(--typography-body-s-semibold-font-size);
      line-height: var(--typography-body-s-semibold-line-height);
      font-weight: var(--typography-body-s-semibold-font-weight);
      text-align: center;
    }

    .head::before {
      content: "";
    }

    .channels {
      display: contents;
    }

    .warn {
      grid-column: 1 / -1;
    }

    /* Die Spaltenüberschrift nennt den Kanal; das Etikett bleibt für Hilfstechnik. */
    .cell :global(.choice label) {
      position: absolute;
      width: 1px;
      height: 1px;
      min-height: 0;
      overflow: hidden;
      clip-path: inset(50%);
    }

    .cell {
      position: relative;
      display: flex;
      justify-content: center;
    }
  }
</style>
