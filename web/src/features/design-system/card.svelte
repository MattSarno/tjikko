<script lang="ts">
  import type { Snippet } from "svelte";

  let { children }: { children: Snippet } = $props();
</script>

<div>{@render children()}</div>

<style>
  div {
    display: grid;
    gap: var(--medium-space);
    padding: var(--large-space);
    border: var(--chunky-outline) solid var(--ink);
    border-radius: var(--card-radius);
    background: var(--surface);
    box-shadow: var(--chunky-shadow);
  }
</style>
