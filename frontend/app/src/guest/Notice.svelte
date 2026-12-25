<script lang="ts">
  import { CircleX, Info } from "@lucide/svelte";
  import type { Snippet } from "svelte";

  let { variant, children }: { variant: "info" | "danger"; children: Snippet } = $props();
  const Icon = $derived(variant === "danger" ? CircleX : Info);
</script>

<div class="g-notice g-{variant}" role={variant === "danger" ? "alert" : undefined}>
  <Icon class="g-icon" aria-hidden="true" />
  <p>{@render children()}</p>
</div>
