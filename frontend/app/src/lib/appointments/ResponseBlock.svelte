<script lang="ts">
  import type { ResponseStatus } from "@chronos/api";
  import { Check, X } from "@lucide/svelte";
  import { tick } from "svelte";
  import Alert from "#lib/components/Alert.svelte";
  import Badge from "#lib/components/Badge.svelte";
  import Button from "#lib/components/Button.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import { t } from "#lib/i18n";
  import { setResponse, type AppointmentDetail } from "./api";
  import { blockView, type ClosedReason } from "./response-state";

  type Props = {
    appointment: Pick<AppointmentDetail, "id" | "kind" | "status" | "starts_at" | "my_response">;
    /** Die Antwort ist gespeichert; die Ansicht übernimmt sie, ohne neu zu laden. */
    onsaved: (status: ResponseStatus) => void;
    /** Der Termin ist nicht mehr verfügbar: Die Seite dahinter ist veraltet. */
    onstale: () => void;
  };

  let { appointment, onsaved, onstale }: Props = $props();

  let saving = $state<ResponseStatus>();
  let failed = $state(false);
  let gone = $state(false);
  // Der Server kann früher als die Uhr des Browsers „begonnen“ oder „abgesagt“ melden.
  let serverClosed = $state<ClosedReason>();
  let buttons = $state<HTMLElement>();

  const view = $derived(
    serverClosed ? { kind: "readonly" as const, reason: serverClosed, response: appointment.my_response } : blockView(appointment, appointment.my_response, Date.now()),
  );
  const open = $derived(view.kind === "editable" && appointment.my_response === null);

  const badge = $derived.by(() => {
    if (open) return { variant: "warning" as const, text: t("response-status-open") };
    if (view.kind !== "readonly") return undefined;
    if (view.response === "accepted") return { variant: "success" as const, text: t("response-status-yes") };
    if (view.response === "declined") return { variant: "danger" as const, text: t("response-status-no") };
    return { variant: "neutral" as const, text: t("response-status-none") };
  });

  async function choose(status: ResponseStatus) {
    if (saving || gone || status === appointment.my_response) return;
    saving = status;
    failed = false;
    const result = await setResponse(appointment.id, status);
    saving = undefined;
    if (result.kind === "saved") onsaved(result.status);
    else if (result.kind === "closed") serverClosed = result.reason;
    else if (result.kind === "gone") {
      gone = true;
      onstale();
    } else failed = true;
    // Der Button war beim Speichern deaktiviert und hat den Fokus verloren.
    await tick();
    if (result.kind !== "closed" && result.kind !== "gone") buttons?.querySelector<HTMLElement>(`[data-response="${status}"]`)?.focus();
  }

  const answers = [
    { status: "accepted", label: "response-yes", icon: Check, chosen: "primary" },
    { status: "declined", label: "response-no", icon: X, chosen: "danger" },
  ] as const;
</script>

{#if view.kind !== "hidden"}
  <section class="block" class:open aria-labelledby="response-title-{appointment.id}">
    <div class="head">
      <h2 id="response-title-{appointment.id}">{t("response-title")}</h2>
      {#if badge}<Badge variant={badge.variant}>{badge.text}</Badge>{/if}
    </div>

    {#if view.kind === "readonly"}
      <p class="muted">{view.reason === "started" ? t("response-closed-started") : t("response-closed-cancelled")}</p>
    {:else}
      <div class="buttons" role="group" aria-labelledby="response-title-{appointment.id}" bind:this={buttons}>
        {#each answers as answer (answer.status)}
          {@const selected = appointment.my_response === answer.status}
          <Button
            variant={selected || saving === answer.status ? answer.chosen : "secondary"}
            data-response={answer.status}
            aria-pressed={selected}
            loading={saving === answer.status}
            disabled={gone || (saving !== undefined && saving !== answer.status)}
            onclick={() => choose(answer.status)}
          >
            <Icon icon={answer.icon} size="md" />{t(answer.label)}
          </Button>
        {/each}
      </div>
      {#if saving}
        <p class="muted" role="status">{t("response-saving")}</p>
      {:else if failed}
        <div class="message"><Alert variant="danger">{t("response-error")}</Alert></div>
      {:else if gone}
        <div class="message"><Alert variant="warning">{t("response-gone")}</Alert></div>
      {/if}
    {/if}
  </section>
{/if}

<style>
  .block {
    box-sizing: border-box;
    margin-top: var(--space-4);
    padding: var(--space-4);
    border: 1px solid var(--border-default);
    border-radius: var(--radius-2xl);
    background: var(--bg-surface);
  }

  .block.open {
    border-color: var(--border-brand);
    background: var(--bg-brand-subtle);
  }

  .head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-1) var(--space-2);
  }

  h2 {
    margin: 0;
    color: var(--text-primary);
    font-size: var(--typography-body-m-semibold-font-size);
    line-height: var(--typography-body-m-semibold-line-height);
    font-weight: var(--typography-body-m-semibold-font-weight);
  }

  .buttons {
    display: flex;
    gap: var(--space-2);
    margin-top: var(--space-3);
  }

  .muted {
    margin: var(--space-2) 0 0;
    color: var(--text-muted);
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
  }

  .message {
    margin-top: var(--space-3);
  }
</style>
