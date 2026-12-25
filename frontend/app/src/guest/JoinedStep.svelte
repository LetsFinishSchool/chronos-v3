<script lang="ts">
  import { ArrowRight } from "@lucide/svelte";
  import { teamPath } from "./flow.svelte";
  import { t } from "./i18n";
  import Notice from "./Notice.svelte";

  let { title, teamId, alreadyMember }: { title: string; teamId: string; alreadyMember: boolean } = $props();
</script>

<p class="g-eyebrow">{t("guest-invited")}</p>
<h1 tabindex="-1" data-focus>{title}</h1>
<Notice variant={alreadyMember ? "info" : "success"}>
  {alreadyMember ? t("guest-join-already", { title }) : t("guest-join-done", { title })}
</Notice>
<a class="g-button" href={teamPath(teamId)}><ArrowRight class="g-icon" aria-hidden="true" />{t("guest-join-to-team")}</a>
