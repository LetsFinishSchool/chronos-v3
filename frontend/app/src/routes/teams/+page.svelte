<script lang="ts">
  import { Plus, RefreshCw } from "@lucide/svelte";
  import { onMount } from "svelte";
  import Alert from "#lib/components/Alert.svelte";
  import Button from "#lib/components/Button.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import List from "#lib/components/List.svelte";
  import { t } from "#lib/i18n";
  import { listTeams, type Team } from "#lib/teams/api";

  type View = { kind: "loading" } | { kind: "error" } | { kind: "ready"; teams: Team[] };

  let view = $state<View>({ kind: "loading" });

  async function load() {
    view = { kind: "loading" };
    try {
      view = { kind: "ready", teams: await listTeams() };
    } catch {
      view = { kind: "error" };
    }
  }

  onMount(load);
</script>

<svelte:head>
  <title>{t("teams-title")}</title>
</svelte:head>

<main>
  <div class="head">
    <h1>{t("teams-title")}</h1>
    <!-- Auf schmalen Bildschirmen bleibt nur das Symbol; der Text bleibt als Name erhalten (QA-005). -->
    <Button disabled={view.kind === "loading"}>
      <span class="create"><Icon icon={Plus} /><span class="label">{t("teams-create")}</span></span>
    </Button>
  </div>

  {#if view.kind === "loading"}
    <List items={[]} emptyText="" loading>{#snippet item()}{/snippet}</List>
  {:else if view.kind === "error"}
    <div class="stack">
      <Alert variant="danger">{t("teams-error")}</Alert>
      <div>
        <Button variant="secondary" onclick={load}>
          <span class="create"><Icon icon={RefreshCw} /><span>{t("teams-retry")}</span></span>
        </Button>
      </div>
    </div>
  {:else if view.teams.length === 0}
    <section class="empty">
      <p>{t("teams-empty-text")}</p>
      <Button>
        <span class="create"><Icon icon={Plus} /><span>{t("teams-empty-create")}</span></span>
      </Button>
    </section>
  {:else}
    <List items={view.teams} emptyText="">
      {#snippet item(team)}{team.name}{/snippet}
    </List>
  {/if}
</main>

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
