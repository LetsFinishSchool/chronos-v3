<script lang="ts">
  import { Plus } from "@lucide/svelte";
  import Badge from "#lib/components/Badge.svelte";
  import Button from "#lib/components/Button.svelte";
  import Icon from "#lib/components/Icon.svelte";
  import IconButton from "#lib/components/IconButton.svelte";
  import { t } from "#lib/i18n";
  import type { Member } from "#lib/teams/api";
  import { isOnlyPerson, memberName } from "#lib/teams/members";

  type Props = {
    members: readonly Member[];
    /** Der Server liefert höchstens 500 Mitglieder; es gibt mehr. */
    truncated: boolean;
    /** Zeigt den Hinweis auf den Einladungslink (nur für Wurzel-Teams, Unter-Teams werden anders gefüllt). */
    inviteHint: boolean;
    /** Nur für Unter-Teams gesetzt: Wurzel-Teams werden über den Einladungslink gefüllt. */
    onadd?: (event: MouseEvent) => void;
    onremove: (event: MouseEvent, member: Member) => void;
    onleave: (event: MouseEvent) => void;
  };

  let { members, truncated, inviteHint, onadd, onremove, onleave }: Props = $props();

  const id = $props.id();
  const lastId = `${id}-last`;
  const headingId = `${id}-heading`;
  const last = $derived(isOnlyPerson(members));

  // Codepunkt statt UTF-16-Einheit, damit Namen mit Emoji am Anfang keine halbe Initiale zeigen.
  function initial(member: Member): string {
    return (Array.from(memberName(member))[0] ?? "").toLocaleUpperCase();
  }
</script>

<section aria-labelledby={headingId}>
  <div class="head">
    <h2 id={headingId}>
      {t("team-members-title")}
      <span class="count">{t(truncated ? "team-members-count-more" : "team-members-count", { count: members.length })}</span>
    </h2>
    {#if onadd}
      <IconButton label={t("team-member-add-action")} data-member-add onclick={onadd}><Icon icon={Plus} size="lg" /></IconButton>
    {/if}
  </div>
  {#if inviteHint && !last}
    <p class="hint">{t("team-members-hint")}</p>
  {/if}
  <ul>
    {#each members as member (member.personId)}
      <li data-member={member.personId} tabindex="-1">
        <span class="avatar" class:guest={member.guest} data-initial={initial(member)} aria-hidden="true"></span>
        <div class="who">
          <span class="name">{memberName(member)}</span>
          {#if member.self}<Badge variant="brand">{t("team-members-self")}</Badge>{/if}
          {#if member.guest}<Badge>{t("team-members-guest")}</Badge>{/if}
        </div>
        <div class="action">
          {#if member.self}
            <Button variant="secondary" data-member-leave disabled={last} aria-describedby={last ? lastId : undefined} onclick={onleave}>
              {t("team-members-leave")}
            </Button>
          {:else}
            <Button variant="secondary" data-member-remove={member.personId} aria-label={t("team-members-remove-aria", { name: memberName(member) })} onclick={(event: MouseEvent) => onremove(event, member)}>
              {t("team-members-remove")}
            </Button>
          {/if}
        </div>
      </li>
    {/each}
  </ul>
  {#if truncated}
    <p class="note">{t("team-members-truncated", { count: members.length })}</p>
  {/if}
  {#if last}
    <p class="note" id={lastId}>{t("team-members-last")}</p>
  {/if}
</section>

<style>
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    margin-bottom: var(--space-3);
  }

  h2 {
    margin: 0;
  }

  li:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: -2px;
  }

  .count {
    color: var(--text-secondary);
    font-weight: normal;
  }

  .hint,
  .note {
    margin: 0 0 var(--space-3);
    color: var(--text-secondary);
    font-size: var(--typography-body-s-regular-font-size);
    line-height: var(--typography-body-s-regular-line-height);
  }

  .note {
    margin: var(--space-3) 0 0;
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
    background: var(--bg-surface);
    border: 1px solid var(--border-default);
    border-radius: var(--radius-xl);
    box-shadow: var(--shadow-glow);
    overflow: hidden;
    color: var(--text-primary);
  }

  li {
    display: grid;
    grid-template-columns: var(--space-10) minmax(0, 1fr);
    align-items: center;
    gap: var(--space-2) var(--space-3);
    min-height: 68px;
    padding: var(--space-3) var(--space-4);
  }

  li + li {
    border-top: 1px solid var(--border-default);
  }

  .avatar {
    display: grid;
    place-items: center;
    width: var(--space-10);
    height: var(--space-10);
    border-radius: var(--radius-full);
    background: var(--bg-brand-subtle);
    color: var(--text-brand);
    font-family: var(--typography-display-font-family), sans-serif;
    font-size: var(--typography-heading-h3-font-size);
    font-weight: var(--typography-display-font-weight);
  }

  .avatar.guest {
    background: var(--bg-muted);
    color: var(--text-secondary);
  }

  /* Die Initiale kommt aus dem Attribut statt aus Text, damit sie nicht in den Namen der Zeile gerät. */
  .avatar::before {
    content: attr(data-initial);
  }

  .who {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    min-width: 0;
  }

  .name {
    min-width: 0;
    overflow-wrap: anywhere;
    font-weight: var(--typography-weight-semibold);
  }

  .action {
    grid-column: 2;
  }

  /* 768 px ist breakpoint.tablet; Variablen gelten in Media Queries nicht. */
  @media (min-width: 768px) {
    li {
      grid-template-columns: var(--space-10) minmax(0, 1fr) auto;
    }

    .action {
      grid-column: 3;
    }
  }
</style>
