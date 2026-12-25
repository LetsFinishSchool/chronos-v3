<script lang="ts">
  import { CircleCheck, CircleX, Info, TriangleAlert } from "@lucide/svelte";
  import type { Snippet } from "svelte";

  type Variant = "info" | "danger" | "success" | "warning";
  let { variant, children }: { variant: Variant; children: Snippet } = $props();
  const icons = { info: Info, danger: CircleX, success: CircleCheck, warning: TriangleAlert };
  const Icon = $derived(icons[variant]);
  const role = $derived(variant === "danger" ? "alert" : variant === "success" ? "status" : undefined);
</script>

<div class="g-notice g-{variant}" {role}>
  <Icon class="g-icon" aria-hidden="true" />
  <p>{@render children()}</p>
</div>
