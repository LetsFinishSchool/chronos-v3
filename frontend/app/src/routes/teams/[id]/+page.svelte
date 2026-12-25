<script lang="ts">
  import { ChevronLeft, RefreshCw } from "@lucide/svelte";
  import { tick } from "svelte";
  import { goto } from "$app/navigation";
  import { page } from "$app/state";
  import type { TeamEntry } from "@chronos/api";
  import { flash } from "#lib/appointments/flash";
  import Alert from "#lib/components/Alert.svelte";
  import Button from "#lib/components/Button.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import { t } from "#lib/i18n";
  import { listMembers, listTeams, type Candidate, type Member } from "#lib/teams/api";
  import MemberAddDialog from "#lib/teams/MemberAddDialog.svelte";
  import MemberRemoveDialog from "#lib/teams/MemberRemoveDialog.svelte";
  import { memberName } from "#lib/teams/members";
  import TeamLeaveDialog from "#lib/teams/TeamLeaveDialog.svelte";
  import TeamMemberList from "#lib/teams/TeamMemberList.svelte";

  type View =
    | { kind: "loading" }
    | { kind: "error" }
    | { kind: "not-found" }
    | { kind: "ready"; team: TeamEntry; parent: TeamEntry | undefined; members: Member[]; truncated: boolean };

  const id = $derived(page.params.id ?? "");

  let view = $state<View>({ kind: "loading" });
  let heading = $state<HTMLElement>();
  let alert = $state<HTMLElement>();
  let notice = $state<string>();
  let noticeAlert = $state<HTMLElement>();
  // Für „Verlassen“ nach einem Neuladen, das die Seite inzwischen auf „nicht gefunden“ gestellt hat.
  let knownName = "";
  let removeOpen = $state(false);
  let removing = $state<Member>();
  let leaveOpen = $state(false);
  let addOpen = $state(false);
  let addedId: string | undefined;
  // Erst beim Schließen des Dialogs einfügen: Dahinter ist die Seite inert, und Hilfstechnik sagt eine dann eingefügte Statusregion nicht an.
  let pendingNotice: string | undefined;
  let removedId: string | undefined;
  let latest = 0;

  /** `silent` lässt die Ansicht stehen (der Dialog davor behält so seinen Platz). */
  async function load(target: string, silent = false): Promise<boolean> {
    const mine = ++latest;
    if (!silent) view = { kind: "loading" };
    let next: View;
    try {
      const [members, teams] = await Promise.all([listMembers(target), listTeams()]);
      const team = teams.find((entry) => entry.id === target);
      if (members.kind === "failed") next = { kind: "error" };
      else if (members.kind === "not-permitted" || !team) next = { kind: "not-found" };
      else {
        const parent = team.parent_team_id ? teams.find((entry) => entry.id === team.parent_team_id) : undefined;
        next = { kind: "ready", team, parent, members: members.members, truncated: members.truncated };
      }
    } catch {
      next = { kind: "error" };
    }
    if (mine !== latest) return false;
    if (silent && next.kind === "error") return true;
    view = next;
    if (next.kind === "ready") knownName = next.team.name;
    return true;
  }

  // Der Router setzt den Fokus auf die Überschrift, sobald die Seite wechselt; zu dem Zeitpunkt lädt die Seite noch und es gibt keine.
  async function focusHeading(): Promise<void> {
    await tick();
    if (document.activeElement === document.body || document.activeElement === null) heading?.focus();
  }

  $effect(() => {
    void load(id).then((current) => {
      if (current) void focusHeading();
    });
  });

  // „Erneut versuchen“ verschwindet mit dem Neuladen; ohne Ziel fiele der Fokus auf body.
  async function retry(): Promise<void> {
    await load(id);
    await tick();
    (heading ?? alert)?.focus();
  }

  function stale() {
    void load(id, true);
  }

  function openRemove(event: MouseEvent, member: Member) {
    removing = member;
    removedId = undefined;
    notice = undefined;
    removeOpen = true;
  }

  // Der Dialog bleibt bis zum Neuladen im Ladezustand, damit die Liste beim Schließen schon ohne die Person dasteht.
  async function removed(member: Member) {
    pendingNotice = t("team-member-removed", { name: memberName(member) });
    removedId = member.personId;
    await load(id, true);
    await tick();
  }

  function removeClosed() {
    notice = pendingNotice;
    pendingNotice = undefined;
    void tick().then(() => {
      // Die Zeile mit dem Auslöser gibt es nicht mehr; der Fokus geht auf die Meldung.
      if (removedId) return (noticeAlert ?? heading)?.focus();
      // Ohne Entfernen (Abbrechen, Fehler, schon weg): zurück an den Auslöser, sonst an die Überschrift.
      const trigger = removing ? document.querySelector<HTMLElement>(`[data-member-remove="${removing.personId}"]`) : null;
      (trigger ?? heading)?.focus();
    });
  }

  function openAdd() {
    notice = undefined;
    addedId = undefined;
    addOpen = true;
  }

  // Wie beim Entfernen bleibt der Dialog bis zum Neuladen im Ladezustand, damit die Person beim Schließen schon in der Liste steht.
  async function added(person: Candidate) {
    pendingNotice = t("team-member-added", { name: memberName(person) });
    addedId = person.personId;
    await load(id, true);
    await tick();
  }

  function addClosed() {
    notice = pendingNotice;
    pendingNotice = undefined;
    void tick().then(() => {
      // Der Fokus geht auf die neue Zeile; ohne Hinzufügen zurück an den Auslöser.
      const row = addedId ? document.querySelector<HTMLElement>(`[data-member="${addedId}"]`) : null;
      const trigger = document.querySelector<HTMLElement>("[data-member-add]");
      (row ?? trigger ?? heading)?.focus();
    });
  }

  function openLeave() {
    notice = undefined;
    leaveOpen = true;
  }

  function leaveClosed() {
    void tick().then(() => {
      const trigger = document.querySelector<HTMLElement>("[data-member-leave]");
      (trigger && !trigger.hasAttribute("disabled") ? trigger : heading)?.focus();
    });
  }

  // Die Seite gibt es für die Person danach nicht mehr: Die Teamliste meldet es.
  async function left() {
    flash(t("team-left", { name: knownName }));
    await goto("/teams");
  }

  const teamName = $derived(view.kind === "ready" ? view.team.name : "");
  const parentName = $derived(view.kind === "ready" ? view.parent?.name : undefined);
</script>

<svelte:head>
  <title>{view.kind === "ready" ? view.team.name : view.kind === "not-found" ? t("team-page-not-found-title") : t("team-page-title")}</title>
</svelte:head>

<main>
  <a class="back" href="/teams"><Icon icon={ChevronLeft} size="sm" />{t("team-page-back")}</a>

  {#if notice && view.kind === "ready"}
    <div class="notice"><Alert variant="success" bind:ref={noticeAlert} onclose={() => (notice = undefined)}>{notice}</Alert></div>
  {/if}

  {#if view.kind === "loading"}
    <div aria-busy="true">
      <p class="loading" role="status">{t("list-loading")}</p>
      <div class="skeleton" aria-hidden="true">
        <span class="tile"></span>
        <span class="bars"><span></span><span></span></span>
      </div>
    </div>
  {:else if view.kind === "error"}
    <div class="stack">
      <Alert variant="danger" bind:ref={alert}>{t("team-page-error")}</Alert>
      <div>
        <Button variant="secondary" onclick={retry}><span class="inline"><Icon icon={RefreshCw} />{t("team-page-retry")}</span></Button>
      </div>
    </div>
  {:else if view.kind === "not-found"}
    <!-- Unbekannt, fremd und gelöscht sehen gleich aus und verraten nichts über die Existenz. -->
    <h1 tabindex="-1" bind:this={heading}>{t("team-page-not-found-title")}</h1>
    <p>{t("team-page-not-found-text")}</p>
  {:else}
    <header>
      <span class="avatar" data-initial={Array.from(view.team.name.trim())[0]?.toLocaleUpperCase() ?? ""} aria-hidden="true"></span>
      <div class="heading">
        <h1 tabindex="-1" bind:this={heading}>{view.team.name}</h1>
        {#if view.parent}<p class="parent">{t("team-page-parent", { parent: view.parent.name })}</p>{/if}
      </div>
    </header>
    <TeamMemberList members={view.members} truncated={view.truncated} inviteHint={!view.team.parent_team_id} onadd={view.team.parent_team_id ? openAdd : undefined} onremove={openRemove} onleave={openLeave} />
  {/if}
</main>

<MemberRemoveDialog bind:open={removeOpen} teamId={id} member={removing} onremoved={removed} onstale={stale} onclose={removeClosed} />
<MemberAddDialog bind:open={addOpen} teamId={id} {teamName} {parentName} onadded={added} onstale={stale} onclose={addClosed} />
<TeamLeaveDialog bind:open={leaveOpen} teamId={id} {teamName} onleft={left} onstale={stale} onclose={leaveClosed} />

<style>
  h1 {
    margin: 0;
    overflow-wrap: anywhere;
    hyphens: auto;
  }

  h1:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
    border-radius: var(--radius-md);
  }

  .back {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    min-height: var(--size-control);
    margin-bottom: var(--space-2);
    font-family: var(--typography-nav-font-family), sans-serif;
    font-weight: var(--typography-weight-bold);
    text-decoration: none;
  }

  .back:hover {
    text-decoration: underline;
  }

  header {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    margin-bottom: var(--space-6);
  }

  .heading {
    min-width: 0;
  }

  .parent {
    margin: var(--space-1) 0 0;
    color: var(--text-secondary);
    font-size: var(--typography-body-s-semibold-font-size);
    line-height: var(--typography-body-s-semibold-line-height);
    font-weight: var(--typography-body-s-semibold-font-weight);
    overflow-wrap: anywhere;
  }

  .avatar {
    flex: none;
    display: grid;
    place-items: center;
    width: var(--space-12);
    height: var(--space-12);
    border-radius: var(--radius-lg);
    background: var(--bg-brand-subtle);
    color: var(--text-brand);
    font-family: var(--typography-display-font-family), sans-serif;
    font-size: var(--typography-heading-h3-font-size);
    font-weight: var(--typography-display-font-weight);
  }

  .avatar::before {
    content: attr(data-initial);
  }

  .notice {
    margin-bottom: var(--space-4);
  }

  .stack {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  .inline {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
  }

  .loading {
    margin: 0 0 var(--space-3);
    color: var(--text-muted);
    font-size: var(--typography-body-s-regular-font-size);
  }

  .skeleton {
    display: flex;
    align-items: center;
    gap: var(--space-4);
  }

  .tile {
    flex: none;
    width: var(--space-12);
    height: var(--space-12);
    border-radius: var(--radius-lg);
    background: var(--bg-muted);
  }

  .bars {
    display: grid;
    gap: var(--space-2);
    flex: 1;
  }

  .bars span {
    height: var(--space-4);
    border-radius: var(--radius-md);
    background: var(--bg-muted);
  }

  .bars span:last-child {
    width: 60%;
  }
</style>
