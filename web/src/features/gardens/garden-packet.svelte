<script lang="ts">
  import { readableDate } from "./calendar";
  import type { Garden } from "./garden";
  import MonthSquares from "./month-squares.svelte";
  import PacketBack from "./packet-back.svelte";

  let { garden }: { garden: Garden } = $props();

  const [firstSeason] = $derived(garden.seasons);
</script>

<PacketBack>
  <h2>{garden.name}</h2>
  <MonthSquares {...garden.growingSeason} />
  <p>
    <strong>First season</strong><br />
    {readableDate(firstSeason.start)} to {readableDate(firstSeason.end)}
  </p>
</PacketBack>

<style>
  h2,
  p {
    margin: 0;
  }

  h2 {
    font-size: var(--large-font-size);
    overflow-wrap: anywhere;
  }
</style>
