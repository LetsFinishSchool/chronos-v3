<script lang="ts">
  import { RefreshCw } from "@lucide/svelte";
  import { tick, type Snippet } from "svelte";
  import type { AppointmentDetail } from "#lib/appointments/api";
  import Alert from "#lib/components/Alert.svelte";
  import Button from "#lib/components/Button.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import MessageBubble from "#lib/components/MessageBubble.svelte";
  import { t } from "#lib/i18n";
  import { listMessages, type Message } from "./api";
  import MessageComposer from "./MessageComposer.svelte";
  import { messageTime, systemView } from "./view";

  type Props = {
    appointment: AppointmentDetail;
    /** Der Termin ist nicht mehr sichtbar: Die Seite dahinter ist veraltet. */
    onstale: () => void;
    /** Menü an der Bubble einer Nutzernachricht; ohne Angabe gibt es keinen Button (Löschen und Melden folgen mit #419 und #420). */
    menu?: Snippet<[Message]>;
  };

  let { appointment, onstale, menu }: Props = $props();

  type View = "loading" | "error" | "ready";

  let view = $state<View>("loading");
  let messages = $state.raw<Message[]>([]);
  let hasOlder = $state(false);
  let older = $state<string | null>(null);
  let olderLoading = $state(false);
  let olderFailed = $state(false);
  let heading = $state<HTMLElement>();
  let list = $state<HTMLElement>();
  let olderBox = $state<HTMLElement>();
  let latest = 0;
  // Zählt nur die vollständigen Ladungen: Ein stilles Nachladen nach dem Senden darf „Ältere laden“ nicht verwerfen.
  let epoch = 0;

  const appointmentId = $derived(appointment.id);

  async function loadNewest(silent: boolean): Promise<void> {
    const mine = ++latest;
    if (!silent) {
      view = "loading";
      epoch += 1;
    }
    try {
      const result = await listMessages(appointmentId);
      if (mine !== latest) return;
      if (result.kind === "not-found") {
        onstale();
        return;
      }
      messages = silent ? merge(messages, result.page.messages) : result.page.messages;
      if (!silent) {
        hasOlder = result.page.hasOlder;
        older = result.page.older;
        olderFailed = false;
      }
      view = "ready";
    } catch {
      if (mine !== latest) return;
      if (!silent) view = "error";
    }
  }

  // Nach dem Senden bleiben bereits geladene ältere Seiten stehen; Nachrichten Dritter dazwischen kommen mit der frischen Seite.
  function merge(current: Message[], fresh: Message[]): Message[] {
    const first = fresh[0];
    if (!first) return current;
    const cut = current.findIndex((message) => fresh.some((other) => other.id === message.id));
    return [...(cut >= 0 ? current.slice(0, cut) : current), ...fresh];
  }

  async function loadOlder(): Promise<void> {
    if (olderLoading || !older) return;
    olderLoading = true;
    olderFailed = false;
    const mine = epoch;
    const anchor = list?.querySelector<HTMLElement>("li");
    const before = anchor?.getBoundingClientRect().top ?? 0;
    try {
      const result = await listMessages(appointmentId, older);
      if (mine !== epoch) return;
      if (result.kind === "not-found") {
        onstale();
        return;
      }
      messages = [...result.page.messages, ...messages];
      hasOlder = result.page.hasOlder;
      older = result.page.older;
      olderLoading = false;
      await tick();
      if (anchor) window.scrollBy(0, anchor.getBoundingClientRect().top - before);
    } catch {
      if (mine !== epoch) return;
      olderFailed = true;
    } finally {
      olderLoading = false;
    }
    // Der Button war beim Laden deaktiviert und hat den Fokus verloren; ohne ältere Seiten gibt es ihn nicht mehr.
    await tick();
    const button = olderBox?.querySelector("button");
    (hasOlder && button ? button : heading)?.focus({ preventScroll: true });
  }

  // „Erneut versuchen“ verschwindet mit dem Neuladen; ohne Ziel fiele der Fokus auf body.
  async function retry(): Promise<void> {
    await loadNewest(false);
    await tick();
    heading?.focus();
  }

  let target = "";
  $effect(() => {
    const next = appointmentId;
    if (next === target) return;
    target = next;
    void loadNewest(false);
  });

  function posted(message: Message): void {
    // Vor dem ersten Laden oder nach einem Fehler fehlen Verlauf und Cursor; dann lädt die ganze Seite neu.
    if (view !== "ready") {
      void loadNewest(false);
      return;
    }
    messages = [...messages, message];
    void loadNewest(true);
  }
</script>

<section class="card" aria-labelledby="messages-title-{appointmentId}">
  <h2 id="messages-title-{appointmentId}" tabindex="-1" bind:this={heading}>{t("messages-title")}</h2>

  {#if view === "loading"}
    <div role="status" class="loading">{t("list-loading")}</div>
    <div class="skeleton" aria-hidden="true"><span></span><span></span><span></span></div>
  {:else if view === "error"}
    <div class="stack">
      <Alert variant="danger">{t("messages-error")}</Alert>
      <div><Button variant="secondary" onclick={retry}><Icon icon={RefreshCw} />{t("messages-retry")}</Button></div>
    </div>
  {:else}
    {#if hasOlder}
      <div class="older" bind:this={olderBox}>
        {#if olderFailed}
          <Alert variant="danger">{t("messages-older-error")}</Alert>
        {/if}
        <Button variant="secondary" loading={olderLoading} onclick={loadOlder}>{olderLoading ? t("button-loading") : t("messages-older")}</Button>
      </div>
    {/if}
    {#if messages.length === 0}
      <div class="empty">
        <p class="empty-title">{t("messages-empty")}</p>
        <p class="empty-hint">{t("messages-empty-hint")}</p>
      </div>
    {:else}
      <ol bind:this={list}>
        {#each messages as message (message.id)}
          {@const time = messageTime(message.created_at, appointment.time_zone)}
          {#if message.kind === "system"}
            {@const system = systemView(message)}
            {#if system}
              <li>
                <MessageBubble variant="system" kind={system.icon} {time} datetime={message.created_at}>
                  {#each system.lines as line, index (index)}{#if index > 0}<br />{/if}{line.text}{/each}
                </MessageBubble>
              </li>
            {/if}
          {:else if message.deleted}
            <li><MessageBubble variant="deleted" /></li>
          {:else if message.mine}
            <li>
              <MessageBubble variant="own" {time} datetime={message.created_at} reported={message.reported_by_me} menu={menu ? () => menu(message) : undefined}>
                {message.body}
              </MessageBubble>
            </li>
          {:else}
            <li>
              <MessageBubble variant="other" name={message.author?.display_name ?? undefined} {time} datetime={message.created_at} reported={message.reported_by_me} menu={menu ? () => menu(message) : undefined}>
                {message.body}
              </MessageBubble>
            </li>
          {/if}
        {/each}
      </ol>
    {/if}
  {/if}

  <MessageComposer {appointment} {onstale} onposted={posted} />
</section>

<style>
  .card {
    box-sizing: border-box;
    margin-top: var(--space-4);
    padding: var(--space-4);
    border: 1px solid var(--border-default);
    border-radius: var(--radius-2xl);
    background: var(--bg-surface);
  }

  h2 {
    margin: 0 0 var(--space-3);
    color: var(--text-primary);
    font-size: var(--typography-heading-h3-font-size);
    line-height: var(--typography-heading-h3-line-height);
    font-weight: var(--typography-heading-h3-font-weight);
  }

  h2:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
    border-radius: var(--radius-md);
  }

  ol {
    display: grid;
    gap: var(--space-3);
    margin: 0 0 var(--space-4);
    padding: 0;
    list-style: none;
  }

  .older {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-3);
    margin-bottom: var(--space-3);
  }

  .older :global(.alert) {
    align-self: stretch;
  }

  .stack {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    margin-bottom: var(--space-4);
  }

  .empty {
    margin-bottom: var(--space-4);
  }

  .empty p {
    margin: 0;
  }

  .empty-title {
    color: var(--text-primary);
    font-size: var(--typography-body-m-semibold-font-size);
    line-height: var(--typography-body-m-semibold-line-height);
    font-weight: var(--typography-body-m-semibold-font-weight);
  }

  .empty-hint {
    color: var(--text-secondary);
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
  }

  .loading {
    margin-bottom: var(--space-3);
    color: var(--text-muted);
    font-size: var(--typography-body-s-regular-font-size);
  }

  .skeleton {
    display: grid;
    gap: var(--space-3);
    margin-bottom: var(--space-4);
  }

  .skeleton span {
    width: 70%;
    height: var(--space-12);
    border-radius: var(--radius-xl);
    background: var(--bg-muted);
  }

  .skeleton span:nth-child(even) {
    justify-self: end;
  }
</style>
