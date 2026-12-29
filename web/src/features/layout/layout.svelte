<script lang="ts">
  import type { Snippet } from "svelte";
  import { ToastContainer } from "../design-system";
  import Header from "./header.svelte";

  let { children }: { children: Snippet } = $props();
</script>

<Header />
<ToastContainer />

<main>{@render children()}</main>

<style>
  main {
    padding: var(--large-space);
  }
</style>
