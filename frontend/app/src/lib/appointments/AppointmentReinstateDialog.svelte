<script lang="ts">
  import { RefreshCw } from "@lucide/svelte";
  import { tick, untrack } from "svelte";
  import Alert from "#lib/components/Alert.svelte";
  import Button from "#lib/components/Button.svelte";
  import Dialog from "#lib/components/Dialog.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import { t } from "#lib/i18n";
  import { getAppointment, reinstateAppointment, type AppointmentDetail } from "./api";

  type Props = {
    open?: boolean;
    id: string;
    /** Titel des Termins für Überschrift und Text. */
    title: string;
    /** Wird nach dem Zurücknehmen aufgerufen, bevor der Dialog schließt. */
    onreinstated: (appointment: AppointmentDetail) => void;
    /** Der Termin ist nicht mehr verfügbar oder schon geplant: Die Seite dahinter ist veraltet. */
    onstale: () => void;
    onclose?: () => void;
  };

  let { open = $bindable(false), id, title, onreinstated, onstale, onclose }: Props = $props();

  type Stage = "ask" | "gone" | "already";

  // Der Titel gilt für den Dialog, so wie er beim Öffnen war: Wird der Termin nicht mehr gefunden, lädt die Seite dahinter ohne Titel neu.
  let shownTitle = $state("");
  let busy = $state(false);
  let failed = $state(false);
  let stage = $state<Stage>("ask");
  let failedAlert = $state<HTMLElement>();
  // Schließt die Person den Dialog während des Zurücknehmens, gehört die späte Antwort zu einem früheren Öffnen.
  let session = 0;

  $effect(() => {
    if (!open) return;
    untrack(() => {
      session += 1;
      shownTitle = title;
      busy = false;
      failed = false;
      stage = "ask";
      void tick().then(() => document.querySelector<HTMLElement>("[data-reinstate-submit]")?.focus());
    });
  });

  // `appointment.reinstate` liefert einen schon geplanten Termin unverändert zurück (#357) und verrät nicht, ob sich etwas geändert hat.
  // Ob die Seite dahinter veraltet war, zeigt darum nur der Stand vor dem Zurücknehmen.
  async function current(): Promise<"cancelled" | "planned" | "gone" | "failed"> {
    try {
      const result = await getAppointment(id);
      if (result.kind === "not-found") return "gone";
      return result.appointment.status === "cancelled" ? "cancelled" : "planned";
    } catch {
      return "failed";
    }
  }

  async function confirm() {
    if (busy) return;
    busy = true;
    failed = false;
    const mine = session;
    let state = await current();
    if (mine !== session) return;
    let reinstated: AppointmentDetail | undefined;
    if (state === "cancelled") {
      const result = await reinstateAppointment(id);
      if (mine !== session) return;
      if (result.kind === "reinstated") reinstated = result.appointment;
      else state = result.kind;
    }
    busy = false;
    if (reinstated) {
      onreinstated(reinstated);
      open = false;
      return;
    }
    if (state === "gone" || state === "planned") {
      stage = state === "gone" ? "gone" : "already";
      onstale();
    } else {
      failed = true;
    }
    await tick();
    if (failed) failedAlert?.focus();
    else document.querySelector<HTMLElement>("[data-reinstate-close]")?.focus();
  }
</script>

<Dialog bind:open stackedActions title={t("appointment-reinstate-title", { title: shownTitle })} {busy} {onclose}>
  {#if stage === "gone"}
    <Alert variant="warning">{t("appointment-gone")}</Alert>
  {:else if stage === "already"}
    <Alert variant="info">{t("appointment-reinstate-already")}</Alert>
  {:else}
    <!-- Auf 320 px scrollt der Inhalt des Dialogs; ohne fokussierbares Element darin erreicht die Tastatur ihn nicht (axe: scrollable-region-focusable). -->
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <div class="body" tabindex="0">
      <p>{t("appointment-reinstate-text", { title: shownTitle })}</p>
      <p class="note">{t("appointment-reinstate-note")}</p>
      {#if failed}<Alert variant="danger" bind:ref={failedAlert}>{t("appointment-reinstate-error")}</Alert>{/if}
    </div>
  {/if}
  {#snippet primaryAction()}
    {#if stage !== "ask"}
      <Button variant="secondary" data-reinstate-close onclick={() => (open = false)}>{t("dialog-close")}</Button>
    {:else}
      <Button variant="primary" loading={busy} data-reinstate-submit onclick={confirm}>
        {#if busy}
          {t("button-loading")}
        {:else}
          <span class="with-icon"><Icon icon={RefreshCw} />{t("appointment-reinstate-submit")}</span>
        {/if}
      </Button>
    {/if}
  {/snippet}
  {#snippet secondaryAction()}
    {#if stage === "ask"}
      <Button variant="secondary" disabled={busy} onclick={() => (open = false)}>{t("button-cancel")}</Button>
    {/if}
  {/snippet}
</Dialog>

<style>
  .body {
    display: grid;
    gap: var(--space-4);
  }

  p {
    margin: 0;
    color: var(--text-primary);
  }

  .note {
    color: var(--text-secondary);
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
  }

  .with-icon {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
  }
</style>
