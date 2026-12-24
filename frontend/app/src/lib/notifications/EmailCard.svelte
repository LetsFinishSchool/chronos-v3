<script lang="ts">
  import { Check, CircleCheck, Clock, RefreshCw, Trash2 } from "@lucide/svelte";
  import { tick, untrack } from "svelte";
  import Alert from "#lib/components/Alert.svelte";
  import Badge from "#lib/components/Badge.svelte";
  import Button from "#lib/components/Button.svelte";
  import Card from "#lib/components/Card.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import TextField from "#lib/components/TextField.svelte";
  import { t } from "#lib/i18n";
  import type { MessageKey } from "#lib/message-keys";
  import { EMAIL_MAX_CHARS, resendConfirmation, setEmail, validateEmail, type EmailError, type Targets } from "./api";
  import EmailRemoveDialog from "./EmailRemoveDialog.svelte";

  type Props = {
    targets: Targets;
    onchange: (targets: Targets) => void;
    /** Die Adresse war schon bestätigt oder entfernt, als die Person „Erneut senden“ gewählt hat: Der Aufrufer lädt neu. */
    onoutdated: () => void | Promise<void>;
  };

  let { targets, onchange, onoutdated }: Props = $props();

  type Notice = { variant: "success" | "warning" | "danger"; key: MessageKey; closable: boolean };

  const FIELD_MESSAGES = {
    required: "notify-email-error-empty",
    invalid: "notify-email-error-invalid",
    "too-long": "notify-email-error-too-long",
  } as const satisfies Record<EmailError, MessageKey>;

  const id = $props.id();
  const resendId = `${id}-resend`;

  const initial = untrack(() => targets.email);
  let value = $state(initial ?? "");
  let fieldError = $state<EmailError>();
  let busy = $state<"save" | "resend">();
  let notice = $state<Notice>();
  let removeOpen = $state(false);
  let field = $state<HTMLElement>();
  let form = $state<HTMLFormElement>();
  let synced = initial;

  // Ändert sich die gespeicherte Adresse von außen (Neuladen nach veraltetem Stand), folgt das Feld.
  $effect(() => {
    const email = targets.email;
    if (email === synced) return;
    synced = email;
    value = email ?? "";
    fieldError = undefined;
  });

  const kind = $derived(targets.email === null ? "none" : targets.emailConfirmed ? "confirmed" : "pending");
  const changed = $derived(value.trim() !== (targets.email ?? ""));

  function edited() {
    fieldError = undefined;
  }

  async function focusField() {
    await tick();
    field?.querySelector("input")?.focus();
  }

  async function save(event: SubmitEvent) {
    event.preventDefault();
    if (busy || !changed) return;
    notice = undefined;
    const invalid = validateEmail(value);
    if (invalid) {
      fieldError = invalid;
      return focusField();
    }
    busy = "save";
    const result = await setEmail(value);
    busy = undefined;
    if (result.kind === "saved") {
      synced = result.targets.email;
      value = result.targets.email ?? value.trim();
      onchange(result.targets);
      return focusField();
    }
    if (result.kind === "invalid") {
      fieldError = result.error;
      return focusField();
    }
    notice = result.kind === "rate-limited" ? { variant: "warning", key: "notify-email-error-rate", closable: false } : { variant: "danger", key: "notify-email-error-save", closable: false };
    // Der gesperrte Button hat den Fokus verloren; er kehrt zurück, damit Tastaturbedienung nicht von vorn beginnt.
    await tick();
    form?.querySelector<HTMLElement>("button[type=submit]")?.focus();
  }

  async function resend() {
    if (busy) return;
    notice = undefined;
    busy = "resend";
    const result = await resendConfirmation();
    busy = undefined;
    if (result.kind === "sent") {
      onchange(result.targets);
      notice = { variant: "success", key: "notify-email-resent", closable: true };
    } else if (result.kind === "outdated") {
      await onoutdated();
      return;
    } else {
      notice = result.kind === "rate-limited" ? { variant: "warning", key: "notify-email-error-rate", closable: false } : { variant: "danger", key: "notify-email-error-resend", closable: false };
    }
    await tick();
    document.getElementById(resendId)?.focus();
  }

  async function removed(next: Targets) {
    synced = next.email;
    value = "";
    fieldError = undefined;
    onchange(next);
    notice = { variant: "success", key: "notify-email-removed", closable: true };
    await focusField();
  }
</script>

<Card title={t("notify-email-title")}>
  <div class="stack">
    <div class="status" aria-live="polite">
      {#if kind === "none"}
        <Badge>{t("notify-email-badge-none")}</Badge>
        <p>{t("notify-email-none")}</p>
      {:else if kind === "pending"}
        <Badge variant="warning" icon={Clock}>{t("notify-email-badge-pending")}</Badge>
        <p>{t("notify-email-pending-text", { email: targets.email ?? "" })}</p>
      {:else}
        <Badge variant="success" icon={CircleCheck}>{t("notify-email-badge-confirmed")}</Badge>
        <p>{t("notify-email-confirmed-text")}</p>
      {/if}
    </div>
    {#if kind === "confirmed" && changed}
      <Alert variant="info">{t("notify-email-change-hint")}</Alert>
    {/if}
    {#if notice}
      <Alert variant={notice.variant} onclose={notice.closable ? () => (notice = undefined) : undefined}>{t(notice.key)}</Alert>
    {/if}
    <form bind:this={form} onsubmit={save} novalidate>
      <div bind:this={field}>
        <TextField
          label={t("notify-email-label")}
          type="email"
          bind:value
          placeholder={t("notify-email-placeholder")}
          autocomplete="email"
          hint={kind === "none" ? t("notify-email-hint") : undefined}
          error={fieldError ? t(FIELD_MESSAGES[fieldError], { max: EMAIL_MAX_CHARS }) : undefined}
          disabled={busy === "save"}
          oninput={edited}
        />
      </div>
      <div class="buttons">
        <Button type="submit" disabled={!changed} loading={busy === "save"}>
          {#if busy === "save"}{t("button-loading")}{:else}<span class="inline"><Icon icon={Check} />{t("notify-email-save")}</span>{/if}
        </Button>
        {#if kind === "pending"}
          <Button variant="secondary" id={resendId} disabled={busy === "save"} loading={busy === "resend"} onclick={resend}>
            {#if busy === "resend"}{t("button-loading")}{:else}<span class="inline"><Icon icon={RefreshCw} />{t("notify-email-resend")}</span>{/if}
          </Button>
        {/if}
        {#if kind !== "none"}
          <Button variant="secondary" disabled={busy !== undefined} onclick={() => (removeOpen = true)}>
            <span class="inline"><Icon icon={Trash2} />{t("notify-email-remove")}</span>
          </Button>
        {/if}
      </div>
    </form>
  </div>
</Card>

<EmailRemoveDialog bind:open={removeOpen} email={targets.email ?? ""} confirmed={targets.emailConfirmed} onremoved={removed} />

<style>
  .stack,
  form {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .status {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-2);
  }

  .status p {
    margin: 0;
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
  }

  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3);
  }

  .inline {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
  }
</style>
