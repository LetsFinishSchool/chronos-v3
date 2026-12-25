<script lang="ts">
  import { RefreshCw } from "@lucide/svelte";
  import { onDestroy, tick, untrack } from "svelte";
  import Alert from "#lib/components/Alert.svelte";
  import Button from "#lib/components/Button.svelte";
  import Dialog from "#lib/components/Dialog.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import TextField from "#lib/components/TextField.svelte";
  import { t } from "#lib/i18n";
  import { addMember, listCandidates, type Candidate } from "#lib/teams/api";
  import { memberName } from "#lib/teams/members";

  type Props = {
    open?: boolean;
    teamId: string;
    teamName: string;
    /** Name des Oberteams; ohne ihn (die Person ist dort kein Mitglied) nennt der Text es allgemein. */
    parentName: string | undefined;
    /** Läuft nach dem Hinzufügen, bevor der Dialog sich schließt; der Dialog bleibt bis dahin im Ladezustand. */
    onadded: (person: Candidate) => void | Promise<void>;
    /** Team oder eigene Mitgliedschaft gibt es nicht mehr: Die Seite lädt neu, der Dialog bleibt mit der Erklärung offen. */
    onstale: () => void;
    onclose?: () => void;
  };

  let { open = $bindable(false), teamId, teamName, parentName, onadded, onstale, onclose }: Props = $props();

  // Die Eingabe löst erst nach einer Pause eine Suche aus, damit nicht jeder Tastendruck den Server fragt.
  const DEBOUNCE_MS = 250;

  type Phase = "loading" | "ready" | "error" | "gone";

  let phase = $state<Phase>("loading");
  let query = $state("");
  let candidates = $state<Candidate[]>([]);
  let truncated = $state(false);
  // Ohne Suchtext und ohne Kandidaten sind alle schon dabei; mit Suchtext fehlt nur der Treffer.
  let nobody = $state(false);
  let selected = $state<string>();
  let busy = $state(false);
  let failed = $state(false);
  let already = $state<string>();
  let failedAlert = $state<HTMLElement>();
  let alreadyAlert = $state<HTMLElement>();
  let timer: ReturnType<typeof setTimeout> | undefined;
  // Zählt Öffnen und Suchen, damit späte Antworten einer früheren Suche oder eines früheren Öffnens verworfen werden.
  let session = 0;
  let search = 0;

  async function load(text: string): Promise<void> {
    const mineSession = session;
    const mine = ++search;
    const result = await listCandidates(teamId, text);
    if (mineSession !== session || mine !== search) return;
    if (result.kind === "loaded") {
      candidates = result.candidates;
      truncated = result.truncated;
      nobody = result.candidates.length === 0 && text.trim() === "";
      if (selected && !result.candidates.some((candidate) => candidate.personId === selected)) selected = undefined;
      phase = "ready";
    } else if (result.kind === "not-permitted") {
      phase = "gone";
      onstale();
      void tick().then(() => document.querySelector<HTMLElement>("[data-member-add-close]")?.focus());
    } else {
      phase = "error";
    }
  }

  function reset() {
    clearTimeout(timer);
    session += 1;
    phase = "loading";
    query = "";
    candidates = [];
    truncated = false;
    nobody = false;
    selected = undefined;
    busy = false;
    failed = false;
    already = undefined;
  }

  $effect(() => {
    if (!open) {
      // Eine noch wartende Suche gehört zu einem Dialog, der nicht mehr da ist.
      untrack(() => {
        clearTimeout(timer);
        session += 1;
      });
      return;
    }
    untrack(() => {
      reset();
      void load("");
      void tick().then(() => document.querySelector<HTMLElement>("[data-member-add-search]")?.focus());
    });
  });

  onDestroy(() => clearTimeout(timer));

  function typed() {
    clearTimeout(timer);
    selected = undefined;
    failed = false;
    already = undefined;
    timer = setTimeout(() => {
      phase = "loading";
      void load(query);
    }, DEBOUNCE_MS);
  }

  async function retry() {
    phase = "loading";
    await load(query);
    await tick();
    const target = (phase as Phase) === "error" ? "[data-member-add-retry]" : "[data-member-add-search]";
    document.querySelector<HTMLElement>(target)?.focus();
  }

  async function confirm() {
    const person = candidates.find((candidate) => candidate.personId === selected);
    if (busy || !person) return;
    busy = true;
    failed = false;
    already = undefined;
    const mine = session;
    const result = await addMember(teamId, person.personId);
    if (mine !== session) return;
    if (result.kind === "added") {
      await onadded(person);
      open = false;
      return;
    }
    busy = false;
    if (result.kind === "not-permitted") {
      phase = "gone";
      onstale();
      await tick();
      document.querySelector<HTMLElement>("[data-member-add-close]")?.focus();
      return;
    }
    if (result.kind === "already") {
      already = memberName(person);
      selected = undefined;
      await load(query);
      await tick();
      alreadyAlert?.focus();
      return;
    }
    failed = true;
    await tick();
    failedAlert?.focus();
  }

  const loadError = $derived(parentName ? t("team-member-add-load-error-named", { parent: parentName }) : t("team-member-add-load-error"));
  const canClose = $derived(phase === "gone" || (phase === "ready" && nobody));
</script>

<Dialog bind:open stackedActions title={t("team-member-add-title", { team: teamName })} {busy} {onclose}>
  {#if phase === "gone"}
    <Alert variant="warning">{t("team-member-add-gone")}</Alert>
  {:else if phase === "ready" && nobody}
    <p>{t("team-member-add-empty")}</p>
  {:else}
    <div class="body">
      <p>{parentName ? t("team-member-add-text", { parent: parentName }) : t("team-member-add-text-unnamed-parent")}</p>
      {#if phase === "error"}
        <Alert variant="danger">{loadError}</Alert>
        <div>
          <Button variant="secondary" data-member-add-retry onclick={retry}><span class="inline"><Icon icon={RefreshCw} />{t("team-page-retry")}</span></Button>
        </div>
      {:else}
        <TextField
          type="search"
          label={t("team-member-add-search")}
          placeholder={t("team-member-add-placeholder")}
          autocomplete="off"
          data-member-add-search
          bind:value={query}
          oninput={typed}
          disabled={busy}
        />
        <div aria-busy={phase === "loading"}>
          {#if phase === "loading"}
            <p class="status" role="status">{t("list-loading")}</p>
          {:else if candidates.length === 0}
            <p class="status" role="status">{t("team-member-add-none")}</p>
          {:else}
            <fieldset disabled={busy}>
              <legend class="visually-hidden">{t("team-member-add-choice")}</legend>
              <ul>
                {#each candidates as candidate (candidate.personId)}
                  <li>
                    <label class:chosen={selected === candidate.personId}>
                      <input type="radio" name="member-add-candidate" value={candidate.personId} bind:group={selected} />
                      <span class="avatar" data-initial={(Array.from(memberName(candidate))[0] ?? "").toLocaleUpperCase()} aria-hidden="true"></span>
                      <span class="name">{memberName(candidate)}</span>
                    </label>
                  </li>
                {/each}
              </ul>
            </fieldset>
            {#if truncated}<p class="status">{t("team-member-add-truncated", { count: candidates.length })}</p>{/if}
          {/if}
        </div>
      {/if}
      {#if already}<Alert variant="warning" bind:ref={alreadyAlert}>{t("team-member-add-already", { name: already })}</Alert>{/if}
      {#if failed}<Alert variant="danger" bind:ref={failedAlert}>{t("team-member-add-error")}</Alert>{/if}
    </div>
  {/if}
  {#snippet primaryAction()}
    {#if canClose}
      <Button variant="secondary" data-member-add-close onclick={() => (open = false)}>{t("dialog-close")}</Button>
    {:else}
      <Button variant="primary" loading={busy} disabled={!selected} onclick={confirm}>{busy ? t("button-loading") : t("team-member-add-submit")}</Button>
    {/if}
  {/snippet}
  {#snippet secondaryAction()}
    {#if !canClose}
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

  .status {
    color: var(--text-secondary);
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
  }

  fieldset {
    min-width: 0;
    margin: 0;
    padding: 0;
    border: 0;
  }

  .visually-hidden {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
    max-height: 40dvh;
    overflow-y: auto;
    background: var(--bg-surface);
    border: 1px solid var(--border-default);
    border-radius: var(--radius-xl);
  }

  li + li {
    border-top: 1px solid var(--border-default);
  }

  label {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-height: var(--size-control);
    padding: var(--space-2) var(--space-3);
    cursor: pointer;
  }

  label.chosen {
    background: var(--bg-brand-subtle);
  }

  label:has(input:focus-visible) {
    outline: 2px solid var(--focus-ring);
    outline-offset: -2px;
  }

  input {
    appearance: none;
    flex: none;
    box-sizing: border-box;
    display: grid;
    place-content: center;
    width: var(--space-6);
    height: var(--space-6);
    margin: 0;
    border: 1px solid var(--border-control);
    border-radius: var(--radius-full);
    background: var(--bg-surface);
    cursor: pointer;
  }

  input:checked::before {
    content: "";
    width: var(--space-3);
    height: var(--space-3);
    border-radius: var(--radius-full);
    background: var(--brand-primary);
  }

  .avatar {
    flex: none;
    display: grid;
    place-items: center;
    width: var(--space-8);
    height: var(--space-8);
    border-radius: var(--radius-full);
    background: var(--bg-brand-subtle);
    color: var(--text-brand);
    font-family: var(--typography-display-font-family), sans-serif;
    font-weight: var(--typography-display-font-weight);
  }

  .avatar::before {
    content: attr(data-initial);
  }

  .name {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .inline {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
  }
</style>
