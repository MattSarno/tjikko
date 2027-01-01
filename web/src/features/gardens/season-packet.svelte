<script lang="ts">
  import { readableYears } from "./calendar";
  import PacketButton from "./packet-button.svelte";
  import { seasonStatus, seasonYears, type Season, type SeasonStatus } from "./seasons";
  import seedPacket from "./seed-packet.svg?raw";

  type Props = { season: Season; today: string; isPicked: boolean; onpick: () => void };

  const WINDOW_COLORS: Record<SeasonStatus, string> = {
    "finished": "var(--tan)",
    "growing-now": "var(--leaf)",
    "coming-up": "var(--sky)",
  };

  let { season, today, isPicked, onpick }: Props = $props();

  const years = $derived(seasonYears(season));
</script>

<PacketButton
  drawing={seedPacket}
  color={WINDOW_COLORS[seasonStatus(season, today)]}
  {years}
  label={readableYears(years)}
  {isPicked}
  onclick={onpick}
/>
