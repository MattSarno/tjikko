<script lang="ts">
  import type { Snippet } from "svelte";
  import { readableDate } from "./calendar";
  import type { Garden } from "./garden";
  import MonthSquares from "./month-squares.svelte";
  import PacketBack from "./packet-back.svelte";

  let { garden, children }: { garden: Garden; children?: Snippet } = $props();

  const [firstSeason] = $derived(garden.seasons);
</script>

<PacketBack>
  <h2>{garden.name}</h2>
  <MonthSquares {...garden.growingSeason} />
  <p>
    <strong>First season</strong><br />
    {readableDate(firstSeason.startsOn)} to {readableDate(firstSeason.endsOn)}
  </p>
  {@render children?.()}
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
