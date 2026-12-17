<script lang="ts">
  import { Ban } from "@lucide/svelte";
  import { tick, untrack } from "svelte";
  import Alert from "#lib/components/Alert.svelte";
  import Button from "#lib/components/Button.svelte";
  import Dialog from "#lib/components/Dialog.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import { t } from "#lib/i18n";
  import { cancelAppointment, type AppointmentDetail } from "./api";

  type Props = {
    open?: boolean;
    id: string;
    /** Titel des Termins für Überschrift und Bestätigung. */
    title: string;
    /** Wird nach dem Absagen aufgerufen, bevor der Dialog schließt. */
    oncancelled: (appointment: AppointmentDetail) => void;
    /** Der Termin ist nicht mehr verfügbar: Die Seite dahinter ist veraltet. */
    onstale: () => void;
    onclose?: () => void;
  };

  let { open = $bindable(false), id, title, oncancelled, onstale, onclose }: Props = $props();

  // Der Titel gilt für den Dialog, so wie er beim Öffnen war: Wird der Termin nicht mehr gefunden, lädt die Seite dahinter ohne Titel neu.
  let shownTitle = $state("");
  let busy = $state(false);
  let failed = $state(false);
  let gone = $state(false);
  let failedAlert = $state<HTMLElement>();
  // Schließt die Person den Dialog während des Absagens, gehört die späte Antwort zu einem früheren Öffnen.
  let session = 0;

  $effect(() => {
    if (!open) return;
    untrack(() => {
      session += 1;
      shownTitle = title;
      busy = false;
      failed = false;
      gone = false;
      // Der Fokus gehört nicht auf den Gefahr-Button: Enter soll das Absagen nicht von selbst bestätigen.
      void tick().then(() => document.querySelector<HTMLElement>("[data-cancel-keep]")?.focus());
    });
  });

  async function confirm() {
    if (busy) return;
    busy = true;
    failed = false;
    const mine = session;
    const result = await cancelAppointment(id);
    if (mine !== session) return;
    busy = false;
    if (result.kind === "cancelled") {
      oncancelled(result.appointment);
      open = false;
      return;
    }
    if (result.kind === "gone") {
      gone = true;
      onstale();
    } else {
      failed = true;
    }
    await tick();
    if (result.kind === "failed") failedAlert?.focus();
    else document.querySelector<HTMLElement>("[data-cancel-close]")?.focus();
  }
</script>

<Dialog bind:open stackedActions title={t("appointment-cancel-title", { title: shownTitle })} {busy} {onclose}>
  {#if gone}
    <Alert variant="warning">{t("appointment-gone")}</Alert>
  {:else}
    <div class="body">
      <p>{t("appointment-cancel-text")}</p>
      <p class="note">{t("appointment-cancel-note")}</p>
      {#if failed}<Alert variant="danger" bind:ref={failedAlert}>{t("appointment-cancel-error")}</Alert>{/if}
    </div>
  {/if}
  {#snippet primaryAction()}
    {#if gone}
      <Button variant="secondary" data-cancel-close onclick={() => (open = false)}>{t("dialog-close")}</Button>
    {:else}
      <Button variant="danger" loading={busy} onclick={confirm}>
        {#if busy}
          {t("button-loading")}
        {:else}
          <span class="with-icon"><Icon icon={Ban} />{t("appointment-cancel-submit")}</span>
        {/if}
      </Button>
    {/if}
  {/snippet}
  {#snippet secondaryAction()}
    {#if !gone}
      <Button variant="secondary" disabled={busy} data-cancel-keep onclick={() => (open = false)}>{t("appointment-cancel-keep")}</Button>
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
