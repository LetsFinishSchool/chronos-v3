<script lang="ts">
  import { Info } from "@lucide/svelte";
  import { tick } from "svelte";
  import type { AppointmentDetail } from "#lib/appointments/api";
  import Alert from "#lib/components/Alert.svelte";
  import Button from "#lib/components/Button.svelte";
  import CounterTextArea from "#lib/components/CounterTextArea.svelte";
  import { countChars } from "#lib/components/counter";
  import Icon from "#lib/components/Icon.svelte";
  import { t } from "#lib/i18n";
  import { postMessage, type Message } from "./api";
  import { BODY_MAX_CHARS, isLocked, inputErrorKey } from "./view";

  type Props = {
    appointment: AppointmentDetail;
    onstale: () => void;
    onposted: (message: Message) => void;
  };

  let { appointment, onstale, onposted }: Props = $props();

  let value = $state("");
  let sending = $state(false);
  let failed = $state(false);
  let fieldError = $state<"empty" | "too-long">();
  // Der Server hat abgelehnt, bevor die Seite es wusste; gilt, bis sich der Termin ändert (etwa „findet wieder statt“).
  let serverLocked = $state<"cancelled" | "ended">();
  let sentStatus = $state("");
  let form = $state<HTMLElement>();
  let notice = $state<HTMLElement>();

  const locked = $derived(serverLocked ?? isLocked(appointment));

  $effect(() => {
    void appointment.status;
    void appointment.ends_at;
    serverLocked = undefined;
  });

  function focusField(): Promise<void> {
    return tick().then(() => form?.querySelector("textarea")?.focus());
  }

  async function send(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (sending) return;
    failed = false;
    sentStatus = "";
    const text = value.trim();
    const problem = text === "" ? "empty" : countChars(text) > BODY_MAX_CHARS ? "too-long" : undefined;
    if (problem) {
      fieldError = problem;
      await focusField();
      return;
    }
    sending = true;
    const result = await postMessage(appointment.id, text);
    sending = false;
    if (result.kind === "posted") {
      value = "";
      fieldError = undefined;
      sentStatus = t("message-sent-status");
      onposted(result.message);
    } else if (result.kind === "invalid") fieldError = result.reason;
    else if (result.kind === "locked") serverLocked = result.reason;
    else if (result.kind === "gone") onstale();
    else failed = true;
    // Das Feld war beim Senden deaktiviert und hat den Fokus verloren.
    if (result.kind === "locked") {
      await tick();
      notice?.focus();
    } else if (result.kind !== "gone") await focusField();
  }
</script>

{#if locked}
  <p class="locked" tabindex="-1" bind:this={notice}><Icon icon={Info} size="md" /><span>{t("messages-locked")}</span></p>
{:else}
  <form bind:this={form} onsubmit={send} novalidate>
    {#if failed}
      <Alert variant="danger">{t("message-send-error")}</Alert>
    {/if}
    <CounterTextArea
      label={t("message-input-label")}
      placeholder={t("message-input-placeholder")}
      maxLength={BODY_MAX_CHARS}
      bind:value
      disabled={sending}
      error={fieldError ? t(inputErrorKey(fieldError), { max: BODY_MAX_CHARS }) : undefined}
      oninput={() => (fieldError = undefined)}
    />
    <div class="actions">
      <Button type="submit" loading={sending}>{sending ? t("button-loading") : t("message-send")}</Button>
    </div>
    <div class="sr-only" role="status">{sentStatus}</div>
  </form>
{/if}

<style>
  form {
    display: grid;
    gap: var(--space-3);
  }

  .actions {
    display: flex;
    justify-content: flex-end;
  }

  .locked {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
    box-sizing: border-box;
    margin: 0;
    padding: var(--space-3);
    border: 1px solid var(--border-default);
    border-radius: var(--radius-lg);
    background: var(--bg-muted);
    color: var(--text-secondary);
    font-size: var(--typography-body-m-regular-font-size);
    line-height: var(--typography-body-m-regular-line-height);
  }

  .locked:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }

  .locked :global(svg) {
    flex: none;
    margin-top: calc((var(--typography-body-m-regular-line-height) - var(--size-icon-md)) / 2);
  }

  .sr-only {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
</style>
