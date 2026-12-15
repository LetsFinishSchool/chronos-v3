<script lang="ts">
  import { Calendar, ChevronRight, Plus, RefreshCw } from "@lucide/svelte";
  import { onMount, tick } from "svelte";
  import Alert from "#lib/components/Alert.svelte";
  import Button from "#lib/components/Button.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import List from "#lib/components/List.svelte";
  import { t } from "#lib/i18n";
  import { listTeams, type Team } from "#lib/teams/api";
  import TeamCreateDialog from "#lib/teams/TeamCreateDialog.svelte";

  const TILE_LIMIT = 4;

  type View = { kind: "loading" } | { kind: "error" } | { kind: "ready"; teams: Team[] };

  let view = $state<View>({ kind: "loading" });
  let createOpen = $state(false);
  let heading = $state<HTMLElement>();
  let latest = 0;

  async function load() {
    const mine = ++latest;
    view = { kind: "loading" };
    let next: View;
    try {
      // Unter „Meine Teams“ stehen nur Teams mit Mitgliedschaft; die übrigen Einträge sind Oberteams im Pfad.
      const teams = (await listTeams()).filter((team) => team.member);
      next = { kind: "ready", teams: teams.slice(0, TILE_LIMIT) };
    } catch {
      next = { kind: "error" };
    }
    if (mine === latest) view = next;
  }

  function initial(name: string): string {
    return (Array.from(name.trim())[0] ?? "").toLocaleUpperCase();
  }

  // Der Auslöser (Leerzustand beziehungsweise „Erneut versuchen“) verschwindet beim Neuladen; ohne Ziel fiele der Fokus auf body.
  async function refocus() {
    await tick();
    heading?.focus();
  }

  async function retry() {
    await load();
    await refocus();
  }

  async function created() {
    await load();
    await refocus();
  }

  onMount(() => void load());
</script>

<svelte:head>
  <title>{t("nav-appointments")}</title>
</svelte:head>

<main>
  <h1>{t("nav-appointments")}</h1>

  <section class="next" aria-labelledby="home-next">
    <h2 class="eyebrow" id="home-next">{t("home-next")}</h2>
    <div class="next-card">
      <span class="next-icon" aria-hidden="true"><Icon icon={Calendar} size="lg" /></span>
      <div>
        <p class="next-title">{t("home-next-empty-title")}</p>
        <p class="next-text">{t("home-next-empty-text")}</p>
      </div>
    </div>
  </section>

  <section aria-labelledby="home-teams">
    <div class="section-head">
      <h2 id="home-teams" tabindex="-1" bind:this={heading}>{t("teams-title")}</h2>
      <a class="more" href="/teams">{t("home-teams-all")}<Icon icon={ChevronRight} size="sm" /></a>
    </div>

    {#if view.kind === "loading"}
      <List items={[]} emptyText="" loading>{#snippet item()}{/snippet}</List>
    {:else if view.kind === "error"}
      <div class="stack">
        <Alert variant="danger">{t("teams-error")}</Alert>
        <div>
          <Button variant="secondary" onclick={retry}>
            <Icon icon={RefreshCw} />{t("teams-retry")}
          </Button>
        </div>
      </div>
    {:else if view.teams.length === 0}
      <div class="empty">
        <p>{t("teams-empty-text")}</p>
        <Button onclick={() => (createOpen = true)}><Icon icon={Plus} />{t("teams-empty-create")}</Button>
      </div>
    {:else}
      <ul class="tiles">
        {#each view.teams as team (team.id)}
          <li>
            <a class="tile" href="/teams">
              <span class="avatar" aria-hidden="true">{initial(team.name)}</span>
              <span class="tile-name">{team.name}</span>
            </a>
          </li>
        {/each}
      </ul>
    {/if}
  </section>
</main>

<TeamCreateDialog bind:open={createOpen} oncreated={created} />

<style>
  main > :global(h1) {
    margin-bottom: var(--space-6);
    overflow-wrap: anywhere;
  }

  h2 {
    margin: 0;
    font-family: var(--typography-heading-h2-font-family), sans-serif;
    font-size: var(--typography-heading-h3-font-size);
    line-height: var(--typography-heading-h3-line-height);
    font-weight: var(--typography-heading-h3-font-weight);
  }

  h2:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
    border-radius: var(--radius-md);
  }

  .next {
    margin-bottom: var(--space-10);
  }

  .eyebrow {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin-bottom: var(--space-3);
    color: var(--text-secondary);
    font-family: var(--typography-nav-font-family), sans-serif;
    font-size: var(--typography-body-s-semibold-font-size);
    line-height: var(--typography-body-s-semibold-line-height);
    font-weight: var(--typography-weight-extrabold);
  }

  .eyebrow::before {
    content: "";
    width: var(--space-2);
    height: var(--space-2);
    border-radius: 50%;
    background: var(--bg-accent);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--bg-accent) 40%, transparent);
  }

  .next-card {
    display: flex;
    align-items: flex-start;
    gap: var(--space-4);
    padding: var(--space-6);
    border: 1px solid var(--border-default);
    border-radius: var(--radius-2xl);
    background: var(--bg-surface);
    box-shadow: var(--shadow-glow);
  }

  .next-icon {
    display: grid;
    place-items: center;
    flex: none;
    width: var(--space-12);
    height: var(--space-12);
    border-radius: var(--radius-xl);
    background: var(--bg-accent);
    color: var(--text-on-accent);
  }

  .next-card p {
    margin: 0;
  }

  .next-title {
    color: var(--text-primary);
    font-family: var(--typography-heading-h3-font-family), sans-serif;
    font-size: var(--typography-heading-h3-font-size);
    line-height: var(--typography-heading-h3-line-height);
    font-weight: var(--typography-heading-h3-font-weight);
  }

  .next-text {
    margin-top: var(--space-1);
  }

  .section-head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--space-3);
    margin-bottom: var(--space-4);
  }

  .more {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    min-height: var(--space-6);
    font-family: var(--typography-nav-font-family), sans-serif;
    font-weight: var(--typography-weight-bold);
    text-decoration: none;
    white-space: nowrap;
  }

  .more:hover {
    text-decoration: underline;
  }

  .tiles {
    display: grid;
    gap: var(--space-3);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .tile {
    box-sizing: border-box;
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-height: 72px;
    padding: var(--space-3) var(--space-4);
    border: 1px solid var(--border-default);
    border-radius: var(--radius-xl);
    background: var(--bg-surface);
    color: var(--text-primary);
    text-decoration: none;
    font-weight: var(--typography-weight-semibold);
  }

  .tile:hover {
    border-color: var(--border-brand);
  }

  .tile-name {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .avatar {
    display: grid;
    place-items: center;
    flex: none;
    width: var(--space-10);
    height: var(--space-10);
    border-radius: var(--radius-lg);
    background: var(--bg-brand-subtle);
    color: var(--text-brand);
    font-family: var(--typography-display-font-family), sans-serif;
    font-size: var(--typography-heading-h3-font-size);
    font-weight: var(--typography-weight-extrabold);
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

  /* Wie `.tile:hover` im Entwurf: nur ohne Wunsch nach weniger Bewegung. */
  @media (prefers-reduced-motion: no-preference) {
    .tile {
      transition: transform var(--motion-duration-short) var(--motion-easing-soft);
    }

    .tile:hover {
      transform: translateY(-2px);
    }
  }

  /* 768 px ist breakpoint.tablet; Variablen gelten in Media Queries nicht. */
  @media (min-width: 768px) {
    .tiles {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }
</style>
