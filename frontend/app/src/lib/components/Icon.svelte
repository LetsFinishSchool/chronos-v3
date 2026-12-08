<script lang="ts">
  import type { LucideIcon } from "@lucide/svelte";

  type Props = {
    icon: LucideIcon;
    size?: "sm" | "md" | "lg";
  };

  let { icon: Glyph, size = "md" }: Props = $props();
</script>

<!-- Größe über das Token statt über das Attribut `size`: Variablen gelten in SVG-Attributen nicht. -->
<Glyph
  class="icon"
  style="width: var(--size-icon-{size}); height: var(--size-icon-{size});"
  strokeWidth={2}
  nonScalingStroke
  aria-hidden="true"
/>

<style>
  :global(.icon) {
    flex: none;
    display: block;
  }
</style>
