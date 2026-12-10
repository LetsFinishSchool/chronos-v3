<script lang="ts">
  import { Pencil, Plus, RefreshCw } from "@lucide/svelte";
  import { onMount, tick } from "svelte";
  import Alert from "#lib/components/Alert.svelte";
  import Button from "#lib/components/Button.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import List from "#lib/components/List.svelte";
  import { t } from "#lib/i18n";
  import { listTeams, type Team } from "#lib/teams/api";
  import TeamCreateDialog from "#lib/teams/TeamCreateDialog.svelte";
  import TeamRenameDialog from "#lib/teams/TeamRenameDialog.svelte";

  type View = { kind: "loading" } | { kind: "error" } | { kind: "ready"; teams: Team[] };

  let view = $state<View>({ kind: "loading" });
  let createOpen = $state(false);
  let renameOpen = $state(false);
  let renaming = $state<Team>();
  let renamedNotice = $state(false);
  let renamedId: string | undefined;
  let head = $state<HTMLElement>();
  let trigger: Element | null = null;

  let latest = 0;

  async function load(options: { silent?: boolean } = {}) {
    // Überlappende Aufrufe: nur die jüngste Antwort zählt.
    const mine = ++latest;
    if (!options.silent) view = { kind: "loading" };
    let next: View;
    try {
      next = { kind: "ready", teams: await listTeams() };
    } catch {
      next = { kind: "error" };
    }
    if (mine === latest) view = next;
  }

  // `currentTarget` statt `activeElement`: Safari fokussiert Buttons beim Klick nicht.
  function openCreate(event: MouseEvent) {
    trigger = event.currentTarget as Element;
    renamedId = undefined;
    createOpen = true;
  }

  // Die native Rückgabe des Fokus greift nur, wenn der Browser den Button beim Klick fokussiert hat (Safari tut es nicht).
  // Nach dem Umbenennen sortiert die Liste neu und wird ohne Schlüssel gerendert: Der Auslöser kann dann eine andere Zeile sein.
  // Der Fokus geht deshalb über die Kennung an die Aktion des umbenannten Teams.
  function closed() {
    const renamedAction = renamedId ? document.querySelector(`[data-rename-team="${renamedId}"]`) : null;
    const target = renamedAction ?? trigger;
    if (target?.isConnected) (target as HTMLElement).focus();
    // Schlug das Neuladen fehl, zeigt die Seite den Fehlerzustand und der Auslöser ist verschwunden.
    else head?.querySelector("button")?.focus();
  }

  function openRename(event: MouseEvent, team: Team) {
    trigger = event.currentTarget as Element;
    renaming = team;
    renamedId = undefined;
    renamedNotice = false;
    renameOpen = true;
  }

  // Der Dialog bleibt bis zum Neuladen im Ladezustand, damit die Liste beim Schließen schon den neuen Namen zeigt und `closed` die Aktion findet.
  async function renamed(team: Team) {
    renamedNotice = true;
    renamedId = team.id;
    await load({ silent: true });
    await tick();
  }

  // Ohne Ladezustand bleibt der Kopf-Button bedienbar. Verschwindet der Auslöser (der Button des Leerzustands), bekommt der Kopf-Button den Fokus.
  async function created() {
    await load({ silent: true });
    await tick();
    if (!trigger?.isConnected) head?.querySelector("button")?.focus();
  }

  // Der Ladezustand entfernt den „Erneut versuchen“-Button; ohne Ziel fiele der Fokus auf body.
  async function retry() {
    await load();
    await tick();
    const heading = head?.querySelector("h1");
    heading?.setAttribute("tabindex", "-1");
    heading?.focus();
  }

  onMount(() => void load());
</script>

<svelte:head>
  <title>{t("teams-title")}</title>
</svelte:head>

<main>
  <div class="head" bind:this={head}>
    <h1>{t("teams-title")}</h1>
    <!-- Auf schmalen Bildschirmen bleibt nur das Symbol; der Text bleibt als Name erhalten (QA-005). -->
    <Button disabled={view.kind === "loading"} onclick={openCreate}>
      <span class="create"><Icon icon={Plus} /><span class="label">{t("teams-create")}</span></span>
    </Button>
  </div>

  {#if view.kind === "loading"}
    <List items={[]} emptyText="" loading>{#snippet item()}{/snippet}</List>
  {:else if view.kind === "error"}
    <div class="stack">
      <Alert variant="danger">{t("teams-error")}</Alert>
      <div>
        <Button variant="secondary" onclick={retry}>
          <span class="create"><Icon icon={RefreshCw} /><span>{t("teams-retry")}</span></span>
        </Button>
      </div>
    </div>
  {:else if view.teams.length === 0}
    <section class="empty">
      <p>{t("teams-empty-text")}</p>
      <Button onclick={openCreate}>
        <span class="create"><Icon icon={Plus} /><span>{t("teams-empty-create")}</span></span>
      </Button>
    </section>
  {:else}
    {#if renamedNotice}
      <div class="notice"><Alert variant="success" onclose={() => (renamedNotice = false)}>{t("team-renamed")}</Alert></div>
    {/if}
    <List items={view.teams} emptyText="">
      {#snippet item(team)}
        <div class="line">
          <span class="name">{team.name}</span>
          <Button variant="secondary" data-rename-team={team.id} aria-label={t("team-rename-action", { name: team.name })} onclick={(event: MouseEvent) => openRename(event, team)}>
            <Icon icon={Pencil} />
          </Button>
        </div>
      {/snippet}
    </List>
  {/if}
</main>

<TeamCreateDialog bind:open={createOpen} oncreated={created} onclose={closed} />
<TeamRenameDialog bind:open={renameOpen} team={renaming} onrenamed={renamed} onclose={closed} />

<style>
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    margin-bottom: var(--space-4);
  }

  .head :global(h1) {
    min-width: 0;
    margin: 0;
    overflow-wrap: anywhere;
  }

  .create {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
  }

  .label {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  /* 768 px ist breakpoint.tablet; Variablen gelten in Media Queries nicht. */
  @media (min-width: 768px) {
    .label {
      position: static;
      width: auto;
      height: auto;
      overflow: visible;
      clip-path: none;
      white-space: normal;
    }
  }

  .line {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
  }

  /* 32 Zeichen ohne Leerzeichen sind breiter als 320 px. */
  .name {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .line :global(button) {
    flex: none;
  }

  .notice {
    margin-bottom: var(--space-6);
  }

  .stack {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  .empty {
    box-sizing: border-box;
    max-width: var(--size-text-max);
    padding: var(--space-4);
    background: var(--bg-surface);
    border: 1px solid var(--border-default);
    border-radius: var(--radius-lg);
  }

  .empty p {
    margin: 0 0 var(--space-4);
    color: var(--text-muted);
  }
</style>
