<script lang="ts">
  import { ChevronDown, ChevronRight, Pencil, Plus, Trash2 } from "@lucide/svelte";
  import Badge from "#lib/components/Badge.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import IconButton from "#lib/components/IconButton.svelte";
  import { t } from "#lib/i18n";
  import type { Team } from "#lib/teams/api";
  import type { TeamNode } from "#lib/teams/tree";

  type Props = {
    nodes: readonly TeamNode[];
    /** Kennungen der eingeklappten Teams; der Zustand gehört der Seite, damit er das Neuladen der Liste übersteht. */
    collapsed: ReadonlySet<string>;
    ontoggle: (team: Team) => void;
    onrename: (event: MouseEvent, team: Team) => void;
    oncreatechild: (event: MouseEvent, team: Team) => void;
    ondelete: (event: MouseEvent, team: Team) => void;
  };

  let { nodes, collapsed, ontoggle, onrename, oncreatechild, ondelete }: Props = $props();

  // Der Stil liest die Grenzen als `--indent-narrow`/`--indent-wide`; die Media Query (768 px) steht dort.
  const INDENT_LEVELS_NARROW = 2;
  const INDENT_LEVELS_WIDE = 6;
  const PATH_ANCESTORS = 2;

  // Codepunkt statt UTF-16-Einheit, damit Namen mit Emoji am Anfang keine halbe Initiale zeigen.
  function initial(name: string): string {
    return (Array.from(name.trim())[0] ?? "").toLocaleUpperCase();
  }

  // Die Pfadzeile erscheint erst ab Ebene 3; dann gibt es immer mehr als `PATH_ANCESTORS` Oberteams, das Präfix „… › “ steht also stets.
  function path(node: TeamNode): string {
    return `… › ${node.ancestors.slice(-PATH_ANCESTORS).join(" › ")}`;
  }
</script>

{#snippet branch(level: readonly TeamNode[])}
  {#each level as node (node.team.id)}
    {@const folded = collapsed.has(node.team.id)}
    {@const branchId = `team-children-${node.team.id}`}
    <li aria-level={node.depth + 1}>
      <div class="row" style:--depth={node.depth}>
        <div class="head">
          {#if node.depth > INDENT_LEVELS_NARROW}
            <span class="path" class:narrow-only={node.depth <= INDENT_LEVELS_WIDE}>{path(node)}</span>
          {/if}
          {#if node.children.length > 0}
            <button
              type="button"
              class="toggle"
              data-toggle-team={node.team.id}
              aria-expanded={!folded}
              aria-controls={folded ? undefined : branchId}
              aria-label={t(folded ? "team-tree-expand" : "team-tree-collapse", { name: node.team.name })}
              onclick={() => ontoggle(node.team)}
            >
              <Icon icon={folded ? ChevronRight : ChevronDown} size="lg" />
            </button>
          {/if}
          <span class="avatar" class:muted={!node.team.member} data-initial={initial(node.team.name)} aria-hidden="true"></span>
          <span class="name" class:muted={!node.team.member}>
            {#if node.team.member}<a class="link" href="/teams/{node.team.id}">{node.team.name}</a>{:else}{node.team.name}{/if}
          </span>
          {#if folded}
            <span class="hidden-count">{t("team-tree-descendants", { count: node.descendantCount })}</span>
          {/if}
        </div>
        {#if node.team.member}
          <div class="aside actions">
            <IconButton
              label={t("team-rename-action", { name: node.team.name })}
              data-rename-team={node.team.id}
              onclick={(event) => onrename(event, node.team)}
            >
              <Icon icon={Pencil} size="lg" />
            </IconButton>
            <IconButton label={t("team-child-create-action", { name: node.team.name })} onclick={(event) => oncreatechild(event, node.team)}>
              <Icon icon={Plus} size="lg" />
            </IconButton>
            <IconButton
              label={t("team-delete-action", { name: node.team.name })}
              data-delete-team={node.team.id}
              onclick={(event) => ondelete(event, node.team)}
            >
              <Icon icon={Trash2} size="lg" />
            </IconButton>
          </div>
        {:else}
          <div class="aside"><Badge>{t("team-tree-not-member")}</Badge></div>
        {/if}
      </div>
      {#if node.children.length > 0 && !folded}
        <ul
          id={branchId}
          class="children"
          class:guide-narrow={node.depth < INDENT_LEVELS_NARROW}
          class:guide-wide={node.depth < INDENT_LEVELS_WIDE}
          style:--parent-depth={node.depth}
        >
          {@render branch(node.children)}
        </ul>
      {/if}
    </li>
  {/each}
{/snippet}

<ul class="tree" style:--indent-narrow={INDENT_LEVELS_NARROW} style:--indent-wide={INDENT_LEVELS_WIDE}>
  {@render branch(nodes)}
</ul>

<style>
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .tree {
    --max-depth: var(--indent-narrow);
    box-sizing: border-box;
    background: var(--bg-surface);
    border: 1px solid var(--border-default);
    border-radius: var(--radius-xl);
    box-shadow: var(--shadow-glow);
    overflow: hidden;
    color: var(--text-primary);
    font-size: var(--typography-body-m-regular-font-size);
    line-height: var(--typography-body-m-regular-line-height);
  }

  .row {
    --slot: calc(var(--space-4) + min(var(--depth), var(--max-depth)) * var(--space-6));
    position: relative;
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-height: 68px;
    padding: var(--space-3) var(--space-2) var(--space-3) var(--space-4);
    padding-left: var(--slot);
  }

  /* Der Trenner beginnt an der Ebene der Zeile und kreuzt so keine Führungslinie. */
  .row::before {
    content: "";
    position: absolute;
    top: 0;
    right: 0;
    left: var(--slot);
    border-top: 1px solid var(--border-default);
  }

  .tree > li:first-child > .row::before {
    display: none;
  }

  /* Führungslinie mittig unter dem Knopf des Oberteams, durch alle seine Unter-Teams.
     Unterhalb der Einrückungsgrenze (siehe `--max-depth`) rückt nichts mehr ein, dann gibt es auch keine Linie. */
  .children {
    position: relative;
  }

  .children::before {
    content: "";
    position: absolute;
    top: 0;
    bottom: 0;
    left: calc(var(--space-4) + var(--parent-depth) * var(--space-6) + var(--space-6) / 2);
    display: none;
    border-left: 1px solid var(--border-default);
  }

  .guide-narrow::before {
    display: block;
  }

  /* Die erste Spalte gehört dem Knopf und bleibt auch ohne Knopf frei, damit die Namen fluchten.
     32 Zeichen ohne Leerzeichen sind breiter als 320 px. */
  .head {
    display: grid;
    grid-template-columns: var(--space-6) var(--space-10) minmax(0, 1fr);
    align-items: center;
    column-gap: var(--space-3);
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .path,
  .hidden-count {
    grid-column: 2 / -1;
  }

  .avatar {
    grid-column: 2;
    grid-row: 2;
    display: grid;
    place-items: center;
    width: var(--space-10);
    height: var(--space-10);
    border-radius: var(--radius-lg);
    background: var(--bg-brand-subtle);
    color: var(--text-brand);
    font-family: var(--typography-display-font-family), sans-serif;
    font-size: var(--typography-heading-h3-font-size);
    font-weight: var(--typography-display-font-weight);
  }

  /* Die Initiale kommt aus dem Attribut statt aus Text, damit sie weder in den Namen der Zeile noch in Suchen nach dem Namen gerät. */
  .avatar::before {
    content: attr(data-initial);
  }

  .avatar.muted {
    background: var(--bg-muted);
    color: var(--text-secondary);
  }

  .toggle {
    grid-column: 1;
    grid-row: 2;
    box-sizing: border-box;
    width: var(--space-6);
    height: var(--space-6);
    padding: 0;
    background: none;
    border: 0;
    border-radius: var(--radius-md);
    color: var(--text-secondary);
    cursor: pointer;
  }

  .toggle:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }

  .name {
    grid-column: 3;
    grid-row: 2;
    font-weight: var(--typography-weight-semibold);
  }

  /* Gestreckter Link: Die ganze Zeile führt zur Team-Seite, die Aktionen liegen darüber. */
  .link {
    color: inherit;
    text-decoration: none;
  }

  .link::after {
    content: "";
    position: absolute;
    inset: 0;
  }

  .link:hover {
    text-decoration: underline;
  }

  .link:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: -2px;
    border-radius: var(--radius-md);
  }

  .toggle,
  .actions {
    position: relative;
    z-index: 1;
  }

  .hidden-count {
    grid-row: 3;
    color: var(--text-secondary);
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
  }

  .muted {
    color: var(--text-secondary);
  }

  .path {
    color: var(--text-secondary);
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
  }

  .aside {
    flex: none;
    align-self: flex-start;
  }

  .actions {
    display: flex;
    align-self: flex-end;
  }

  /* 768 px ist breakpoint.tablet; Variablen gelten in Media Queries nicht. */
  @media (min-width: 768px) {
    .tree {
      --max-depth: var(--indent-wide);
    }

    .row {
      flex-direction: row;
      align-items: center;
      justify-content: space-between;
      gap: var(--space-3);
    }

    .aside,
    .actions {
      align-self: auto;
    }

    .narrow-only {
      display: none;
    }

    .guide-wide::before {
      display: block;
    }
  }
</style>
