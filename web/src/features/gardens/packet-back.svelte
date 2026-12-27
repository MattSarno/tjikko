<script lang="ts">
  import type { Snippet } from "svelte";
  import PacketEdge from "./packet-edge.svelte";

  let { children }: { children: Snippet } = $props();
</script>

<PacketEdge>
  <div>{@render children()}</div>
</PacketEdge>

<style>
  div {
    display: flex;
    flex-direction: column;
    gap: var(--small-space);
    padding: var(--medium-space);
    background: var(--surface);
  }
</style>
