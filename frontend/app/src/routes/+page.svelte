<script lang="ts">
  import { session } from "#lib/session";
  import Home from "#lib/start/Home.svelte";
  import GuestStart from "#lib/start/GuestStart.svelte";
</script>

{#if session.status === "signed-in"}
  <Home />
{:else if session.status === "signed-out"}
  <GuestStart />
{:else}
  <!-- Bis die Sitzung bekannt ist, zeigt die Seite weder die Startseite für Abgemeldete noch die der Angemeldeten. -->
  <main aria-busy="true"></main>
{/if}
