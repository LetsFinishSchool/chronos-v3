<script lang="ts">
  import { call } from "@chronos/api";
  import { onMount } from "svelte";
  import AuthShell from "#lib/shell/AuthShell.svelte";

  // Löst wie später jede Seite beim Laden einen Operationsaufruf aus; die Tests beantworten ihn mit 401.
  let outcome = $state("läuft");
  onMount(() => {
    call("team.list", {}).then(
      () => (outcome = "ok"),
      (error: { code: string }) => (outcome = error.code),
    );
  });
</script>

<AuthShell>
  <main>
    <h1>Seite mit Operationsaufruf</h1>
    <p>Ergebnis: {outcome}</p>
  </main>
</AuthShell>
