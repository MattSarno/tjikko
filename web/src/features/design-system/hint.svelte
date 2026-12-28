<script lang="ts">
  import type { Snippet } from "svelte";

  let { id, children }: { id?: string; children: Snippet } = $props();
</script>

<p {id}>{@render children()}</p>

<style>
  p {
    margin: 0;
    color: var(--muted-text);
    font-size: var(--small-font-size);
  }
</style>
