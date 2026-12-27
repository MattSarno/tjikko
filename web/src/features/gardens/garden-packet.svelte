<script lang="ts">
  import { readableDate } from "./calendar";
  import type { Garden } from "./garden";
  import PacketEdge from "./packet-edge.svelte";

  let { garden }: { garden: Garden } = $props();

  const [firstSeason] = $derived(garden.seasons);
</script>

<PacketEdge>
  <div>
    <h2>{garden.name}</h2>
    <p>
      <strong>First season</strong><br />
      {readableDate(firstSeason.start)} to {readableDate(firstSeason.end)}
    </p>
  </div>
</PacketEdge>

<style>
  div {
    display: flex;
    flex-direction: column;
    gap: var(--small-space);
    padding: var(--medium-space);
    background: var(--surface);
  }

  h2,
  p {
    margin: 0;
  }

  h2 {
    font-size: var(--large-font-size);
    overflow-wrap: anywhere;
  }
</style>
