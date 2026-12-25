<script lang="ts">
  import { Plus, RefreshCw, Users } from "@lucide/svelte";
  import { onMount, tick } from "svelte";
  import { SvelteSet } from "svelte/reactivity";
  import type { TeamEntry } from "@chronos/api";
  import { takeFlash } from "#lib/appointments/flash";
  import Alert from "#lib/components/Alert.svelte";
  import Button from "#lib/components/Button.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import { t } from "#lib/i18n";
  import { listTeams, type Team } from "#lib/teams/api";
  import { buildTree } from "#lib/teams/tree";
  import TeamTree from "#lib/teams/TeamTree.svelte";
  import TeamCreateDialog from "#lib/teams/TeamCreateDialog.svelte";
  import TeamChildCreateDialog from "#lib/teams/TeamChildCreateDialog.svelte";
  import TeamDeleteDialog from "#lib/teams/TeamDeleteDialog.svelte";
  import TeamRenameDialog from "#lib/teams/TeamRenameDialog.svelte";

  type View = { kind: "loading" } | { kind: "error" } | { kind: "ready"; teams: TeamEntry[] };

  let view = $state<View>({ kind: "loading" });
  let createOpen = $state(false);
  let renameOpen = $state(false);
  let renaming = $state<Team>();
  let childOpen = $state(false);
  let childParent = $state<Team>();
  let deleteOpen = $state(false);
  let deleting = $state<Team>();
  let notice = $state<string>();
  // Nur im Seitenzustand: Beim Laden ist alles aufgeklappt, nichts wird gespeichert.
  const collapsed = new SvelteSet<string>();
  let renamedId: string | undefined;
  // Die Reihenfolge der Löschen-Aktionen beim Öffnen: Nach dem Löschen ist der Auslöser weg, der Fokus geht an den Nachbarn.
  let deleteActions: string[] = [];
  let deletedId: string | undefined;
  let deleteTriggered = false;
  let head = $state<HTMLElement>();
  let trigger: Element | null = null;
  let triggerTeamId: string | undefined;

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
    triggerTeamId = undefined;
    renamedId = undefined;
    deletedId = undefined;
    deleteTriggered = false;
    createOpen = true;
  }

  // Die native Rückgabe des Fokus greift nur, wenn der Browser den Button beim Klick fokussiert hat (Safari tut es nicht).
  // Nach dem Umbenennen sortiert der Server neu und der Baum wird aus der neuen Liste aufgebaut; die Kennung ist der stabile Anker für die Aktion des umbenannten Teams.
  function closed() {
    if (deletedId) return focusAfterDeletion(deletedId);
    const renamedAction = renamedId ? document.querySelector(`[data-rename-team="${renamedId}"]`) : null;
    const target = renamedAction ?? trigger;
    const ancestorToggle = collapsedAncestorToggle();
    if (target?.isConnected) (target as HTMLElement).focus();
    else if (ancestorToggle) ancestorToggle.focus();
    // Der Auslöser ist verschwunden: Das Team war schon gelöscht, oder das Neuladen schlug fehl und die Seite zeigt den Fehlerzustand.
    else if (deleteTriggered) focusHeading();
    else head?.querySelector("button")?.focus();
  }

  // Ein Oberteam wurde eingeklappt, während der Dialog offen war: Der Auslöser ist nicht mehr im Baum, sichtbar bleibt der Knopf des äußersten eingeklappten Oberteams.
  function collapsedAncestorToggle(): HTMLElement | null {
    if (!triggerTeamId || view.kind !== "ready") return null;
    const parents = new Map(view.teams.map((team) => [team.id, team.parent_team_id]));
    const seen = new Set<string>();
    let outermost: string | undefined;
    for (let id = parents.get(triggerTeamId); id && !seen.has(id); id = parents.get(id)) {
      seen.add(id);
      if (collapsed.has(id)) outermost = id;
    }
    return outermost ? document.querySelector<HTMLElement>(`[data-toggle-team="${outermost}"]`) : null;
  }

  function openRename(event: MouseEvent, team: Team) {
    trigger = event.currentTarget as Element;
    triggerTeamId = team.id;
    renaming = team;
    renamedId = undefined;
    deletedId = undefined;
    deleteTriggered = false;
    notice = undefined;
    renameOpen = true;
  }

  function openCreateChild(event: MouseEvent, team: Team) {
    trigger = event.currentTarget as Element;
    triggerTeamId = team.id;
    childParent = team;
    renamedId = undefined;
    deletedId = undefined;
    deleteTriggered = false;
    notice = undefined;
    childOpen = true;
  }

  function openDelete(event: MouseEvent, team: Team) {
    trigger = event.currentTarget as Element;
    triggerTeamId = team.id;
    deleteActions = [...document.querySelectorAll<HTMLElement>("[data-delete-team]")].map((action) => action.dataset.deleteTeam!);
    deleting = team;
    renamedId = undefined;
    deletedId = undefined;
    deleteTriggered = true;
    notice = undefined;
    deleteOpen = true;
  }

  // Der Dialog bleibt bis zum Neuladen im Löschzustand; `closed` sieht dann den neuen Baum.
  async function deleted() {
    notice = t("team-deleted");
    deletedId = deleting?.id;
    await load({ silent: true });
    await tick();
  }

  function toggle(team: Team) {
    if (!collapsed.delete(team.id)) collapsed.add(team.id);
  }

  function unavailable() {
    void load({ silent: true });
  }

  // Der Auslöser ist verschwunden; ohne Ziel fiele der Fokus auf body.
  function focusAfterDeletion(id: string) {
    const index = deleteActions.indexOf(id);
    const neighbours = [...deleteActions.slice(index + 1), ...deleteActions.slice(0, index).reverse()];
    for (const neighbour of neighbours) {
      const action = document.querySelector<HTMLElement>(`[data-delete-team="${neighbour}"]`);
      if (action) return action.focus();
    }
    focusHeading();
  }

  function focusHeading() {
    const heading = head?.querySelector("h1");
    heading?.setAttribute("tabindex", "-1");
    heading?.focus();
  }

  // Der Dialog bleibt bis zum Neuladen im Ladezustand, damit die Liste beim Schließen schon den neuen Namen zeigt und `closed` die Aktion findet.
  async function renamed(team: Team) {
    notice = t("team-renamed");
    renamedId = team.id;
    await load({ silent: true });
    await tick();
  }

  // Wie beim Umbenennen bleibt der Dialog bis zum Neuladen im Ladezustand. Der Auslöser (die Aktion des Oberteams) bleibt im Baum und bekommt den Fokus zurück.
  async function childCreated(team: Team, parent: Team) {
    collapsed.delete(parent.id);
    notice = t("team-child-created", { name: team.name, parent: parent.name });
    await load({ silent: true });
    await tick();
  }

  // Das Oberteam ist weg oder die Mitgliedschaft endete: Der Baum soll den heutigen Stand zeigen, der Dialog bleibt mit der Erklärung offen.
  async function childUnavailable() {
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
    focusHeading();
  }

  onMount(() => {
    notice = takeFlash();
    void load();
  });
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

  {#if notice && view.kind !== "loading"}
    <div class="notice"><Alert variant="success" onclose={() => (notice = undefined)}>{notice}</Alert></div>
  {/if}

  {#if view.kind === "loading"}
    <div aria-busy="true">
      <p class="visually-hidden" role="status">{t("list-loading")}</p>
      <ul class="skeleton-list" aria-hidden="true">
        {#each [false, true, false] as short}
          <li><span class="skeleton avatar-skeleton"></span><span class="skeleton line" class:short></span></li>
        {/each}
      </ul>
    </div>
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
      <span class="empty-art" aria-hidden="true"><Icon icon={Users} size="lg" /></span>
      <p>{t("teams-empty-text")}</p>
      <Button onclick={openCreate}>
        <span class="create"><Icon icon={Plus} /><span>{t("teams-empty-create")}</span></span>
      </Button>
    </section>
  {:else}
    <TeamTree nodes={buildTree(view.teams)} {collapsed} ontoggle={toggle} onrename={openRename} oncreatechild={openCreateChild} ondelete={openDelete} />
  {/if}
</main>

<TeamCreateDialog bind:open={createOpen} oncreated={created} onclose={closed} />
<TeamRenameDialog bind:open={renameOpen} team={renaming} onrenamed={renamed} onclose={closed} />
<TeamChildCreateDialog bind:open={childOpen} parent={childParent} oncreated={childCreated} onunavailable={childUnavailable} onclose={closed} />
<TeamDeleteDialog bind:open={deleteOpen} team={deleting} ondeleted={deleted} onunavailable={unavailable} onclose={closed} />

<style>
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    margin-bottom: var(--space-6);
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

  .label,
  .visually-hidden {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  /* Wie `btn-adaptive` im Entwurf Lagerfeuer: mobil ein runder Knopf nur mit Symbol. */
  @media not (min-width: 768px) {
    .head :global(.button) {
      width: var(--size-control);
      padding: 0;
    }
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
    display: grid;
    justify-items: center;
    gap: var(--space-4);
    padding: var(--space-10) var(--space-6);
    background: var(--bg-surface);
    border: 1px solid var(--border-default);
    border-radius: var(--radius-2xl);
    text-align: center;
  }

  .empty p {
    margin: 0;
    color: var(--text-secondary);
  }

  .empty-art {
    display: grid;
    place-items: center;
    width: 72px;
    height: 72px;
    border-radius: var(--radius-full);
    background: var(--bg-accent);
    color: var(--text-on-accent);
  }

  .skeleton-list {
    margin: 0;
    padding: 0;
    list-style: none;
    background: var(--bg-surface);
    border: 1px solid var(--border-default);
    border-radius: var(--radius-xl);
    box-shadow: var(--shadow-glow);
    overflow: hidden;
  }

  .skeleton-list li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-height: 68px;
    padding: var(--space-3) var(--space-4);
  }

  .skeleton-list li + li {
    border-top: 1px solid var(--border-default);
  }

  .skeleton {
    background: var(--bg-muted);
  }

  .avatar-skeleton {
    flex: none;
    width: var(--space-10);
    height: var(--space-10);
    border-radius: var(--radius-lg);
  }

  .line {
    flex: 1;
    max-width: 220px;
    height: var(--space-3);
    border-radius: var(--radius-full);
  }

  .line.short {
    max-width: 140px;
  }

  @media (prefers-reduced-motion: no-preference) {
    .skeleton {
      background: linear-gradient(90deg, var(--bg-muted) 0%, var(--bg-surface) 50%, var(--bg-muted) 100%) 0 0 / 200% 100%;
      animation: shimmer 1.4s linear infinite;
    }
  }

  @keyframes shimmer {
    to {
      background-position: -200% 0;
    }
  }
</style>
