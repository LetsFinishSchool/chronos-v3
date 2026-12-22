<script lang="ts">
  import { ChevronDown, ChevronRight, CircleCheck, CircleX, Clock, RefreshCw } from "@lucide/svelte";
  import type { LucideIcon } from "@lucide/svelte";
  import { tick, untrack } from "svelte";
  import Alert from "#lib/components/Alert.svelte";
  import Button from "#lib/components/Button.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import { t } from "#lib/i18n";
  import { getResponseSummary, type ResponseSummary } from "./api";
  import { groupViews, type GroupKey } from "./summary-view";

  type Props = {
    appointmentId: string;
    /** Ändert sich der Wert, lädt die Übersicht neu, ohne die Ansicht zu ersetzen. */
    refresh?: number;
    /** Der Termin ist nicht mehr sichtbar: Die Seite dahinter ist veraltet. */
    onstale: () => void;
  };

  let { appointmentId, refresh = 0, onstale }: Props = $props();

  type View = { kind: "loading" } | { kind: "gone" } | { kind: "error" } | { kind: "ready"; summary: ResponseSummary };

  let view = $state<View>({ kind: "loading" });
  let expanded = $state<Record<GroupKey, boolean>>({ accepted: true, declined: true, open: true });
  let heading = $state<HTMLElement>();
  let latest = 0;

  // `silent`: Beim Neuladen bleibt der alte Stand stehen, bis der neue da ist. Ein Fehler dabei zeigt die Fehlermeldung, weil die alten Zahlen sonst still falsch wären.
  async function load(silent: boolean): Promise<void> {
    const mine = ++latest;
    if (!silent) view = { kind: "loading" };
    let next: View | "not-found";
    try {
      const result = await getResponseSummary(appointmentId);
      next = result.kind === "found" ? { kind: "ready", summary: result.summary } : "not-found";
    } catch {
      next = { kind: "error" };
    }
    if (mine !== latest) return;
    if (next === "not-found") {
      view = { kind: "gone" };
      onstale();
      return;
    }
    view = next;
  }

  let loaded = false;
  // Die Eigenschaft liest den Zustand der Detailseite; ohne `$derived` liefe die Ladung bei jeder Änderung dort neu (bei `not_found` endlos).
  const target = $derived(appointmentId);
  $effect(() => {
    void target;
    void refresh;
    const silent = loaded;
    loaded = true;
    untrack(() => void load(silent));
  });

  // „Erneut versuchen“ verschwindet mit dem Neuladen; ohne Ziel fiele der Fokus auf body.
  async function retry(): Promise<void> {
    await load(false);
    await tick();
    heading?.focus();
  }

  const icons: Record<GroupKey, { icon: LucideIcon; color: string }> = {
    accepted: { icon: CircleCheck, color: "success" },
    declined: { icon: CircleX, color: "danger" },
    open: { icon: Clock, color: "muted" },
  };

  const groups = $derived(view.kind === "ready" ? groupViews(view.summary, t("answers-unnamed")) : []);
  const visible = $derived(view.kind === "gone" ? false : view.kind !== "ready" || view.summary.responds);
</script>

{#if visible}
  <section class="card" aria-labelledby="answers-title-{appointmentId}">
    <h2 id="answers-title-{appointmentId}" tabindex="-1" bind:this={heading}>{t("answers-title")}</h2>

    {#if view.kind === "loading"}
      <div role="status" class="loading">{t("list-loading")}</div>
      <div class="skeleton" aria-hidden="true"><span></span><span></span><span></span></div>
    {:else if view.kind === "error"}
      <div class="stack">
        <Alert variant="danger">{t("answers-error")}</Alert>
        <div><Button variant="secondary" onclick={retry}><Icon icon={RefreshCw} />{t("appointments-retry")}</Button></div>
      </div>
    {:else}
      {#each groups as group (group.key)}
        {@const open = expanded[group.key]}
        {@const id = `answers-${group.key}-${appointmentId}`}
        <div class="group">
          <button type="button" class="head" aria-expanded={open} aria-controls={id} onclick={() => (expanded[group.key] = !open)}>
            <span class="symbol {icons[group.key].color}"><Icon icon={icons[group.key].icon} size="md" /></span>
            <span class="label">{t(group.label)} ({group.count})</span>
            <span class="chevron"><Icon icon={open ? ChevronDown : ChevronRight} size="md" /></span>
          </button>
          <div {id} class="body">
            {#if open}
              {#if group.people.length === 0}
                <p class="muted">{t("answers-nobody")}</p>
              {:else}
                <ul>
                  {#each group.people as person (person.id)}
                    <li>{person.name}</li>
                  {/each}
                </ul>
                {#if group.more > 0}<p class="muted more">{t("answers-more", { count: group.more })}</p>{/if}
              {/if}
            {/if}
          </div>
        </div>
      {/each}
    {/if}
  </section>
{/if}

<style>
  .card {
    box-sizing: border-box;
    margin-top: var(--space-4);
    padding: var(--space-5);
    border: 1px solid var(--border-default);
    border-radius: var(--radius-2xl);
    background: var(--bg-surface);
  }

  h2 {
    margin: 0 0 var(--space-2);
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

  .head {
    box-sizing: border-box;
    display: flex;
    align-items: center;
    gap: var(--space-2);
    width: 100%;
    min-height: var(--size-control);
    padding: 0;
    border: 0;
    border-radius: var(--radius-md);
    background: none;
    color: var(--text-primary);
    font: inherit;
    font-weight: var(--typography-body-m-semibold-font-weight);
    text-align: left;
    cursor: pointer;
  }

  .head:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }

  .label {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .symbol {
    display: flex;
  }

  .success {
    color: var(--text-success);
  }

  .danger {
    color: var(--text-danger);
  }

  .muted {
    color: var(--text-muted);
  }

  .chevron {
    display: flex;
    color: var(--text-secondary);
  }

  .body {
    padding-left: calc(var(--size-icon-md) + var(--space-2));
  }

  ul {
    margin: 0 0 var(--space-2);
    padding: 0;
    list-style: none;
    columns: 1;
  }

  /* 768 px ist breakpoint.tablet; 180 px Mindestbreite je Spalte sind ein Maß ohne Token (Wireframe S19). */
  @media (min-width: 768px) {
    ul {
      columns: 3 180px;
      column-gap: var(--space-4);
    }
  }

  li {
    break-inside: avoid;
    padding: var(--space-1) 0;
    overflow-wrap: anywhere;
  }

  p {
    margin: 0 0 var(--space-2);
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
  }

  .loading {
    color: var(--text-muted);
    font-size: var(--typography-body-s-regular-font-size);
  }

  .skeleton {
    display: grid;
    gap: var(--space-2);
    margin-top: var(--space-2);
  }

  .skeleton span {
    height: var(--size-control);
    border-radius: var(--radius-md);
    background: var(--bg-muted);
  }

  .stack {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }
</style>
