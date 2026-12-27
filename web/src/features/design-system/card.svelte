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
    border: var(--border-width) solid var(--line);
    border-radius: var(--card-radius);
    background: var(--surface);
  }
</style>
