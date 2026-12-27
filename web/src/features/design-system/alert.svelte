<script lang="ts">
  import type { Snippet } from "svelte";

  let { children }: { children: Snippet } = $props();
</script>

<p role="alert">{@render children()}</p>

<style>
  p {
    margin: 0;
    color: var(--error);
    font-size: var(--small-font-size);
  }
</style>
