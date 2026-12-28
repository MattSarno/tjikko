<script lang="ts">
  import type { Snippet } from "svelte";

  let { children }: { children: Snippet } = $props();
</script>

<div class="edge">{@render children()}</div>

<style>
  .edge {
    box-sizing: border-box;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    width: 100%;
    height: 100%;
    aspect-ratio: var(--packet-shape);
    padding: var(--chunky-outline);
    border-radius: var(--card-radius);
    background: var(--ink);
    box-shadow: var(--chunky-shadow);
  }

  .edge > :global(*) {
    border-radius: calc(var(--card-radius) - var(--chunky-outline));
  }
</style>
