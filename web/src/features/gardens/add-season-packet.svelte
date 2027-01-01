<script lang="ts">
  import { readableYears } from "./calendar";
  import emptySeedPacket from "./empty-seed-packet.svg?raw";
  import PacketButton from "./packet-button.svelte";
  import { seasonYears, type Season } from "./seasons";

  let { season, onclick }: { season: Season; onclick: () => void } = $props();

  const years = $derived(seasonYears(season));
</script>

<PacketButton
  drawing={emptySeedPacket}
  color="var(--muted-text)"
  {years}
  label="Add {readableYears(years)}"
  {onclick}
/>
