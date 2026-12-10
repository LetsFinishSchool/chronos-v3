<script lang="ts">
  import { onMount, type Snippet } from "svelte";
  import { initSession, session } from "#lib/session";
  import AppBar from "./AppBar.svelte";
  import EndedView from "./EndedView.svelte";
  import RedirectingView from "./RedirectingView.svelte";

  let { children }: { children: Snippet } = $props();

  onMount(initSession);
</script>

{#if session.status === "signed-in"}
  <AppBar />
{/if}

{#if session.status === "redirecting"}
  <RedirectingView />
{:else if session.status === "ended"}
  <EndedView />
{:else}
  {@render children()}
{/if}
