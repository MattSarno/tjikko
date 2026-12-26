<script lang="ts">
  import type { Snippet } from "svelte";
  import Header from "./header.svelte";

  let { children }: { children: Snippet } = $props();
</script>

<Header />

<main>{@render children()}</main>

<style>
  main {
    padding: var(--large-space);
  }
</style>
