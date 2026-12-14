<script lang="ts">
  import { onDestroy, type Snippet } from "svelte";
  import { initInstance } from "#lib/instance";
  import { initSession, session } from "#lib/session";
  import AppBar from "./AppBar.svelte";
  import EndedView from "./EndedView.svelte";
  import RedirectingView from "./RedirectingView.svelte";

  let { children }: { children: Snippet } = $props();

  // Beim Erzeugen, nicht erst in onMount: Seiten darin rufen Operationen in ihrem eigenen onMount auf, und das läuft vor dem der Hülle.
  onDestroy(initSession());
  initInstance();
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
