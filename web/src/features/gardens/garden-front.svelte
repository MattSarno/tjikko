<script lang="ts">
  import { readableMonthDay } from "./calendar";
  import type { Garden } from "./garden";
  import PacketFront from "./packet-front.svelte";

  let { garden }: { garden: Garden } = $props();

  const { start, end } = $derived(garden.growingSeason);
</script>

<PacketFront name={garden.name} season="{readableMonthDay(start)} to {readableMonthDay(end)}" />
