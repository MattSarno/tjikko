<script lang="ts">
  import SeasonDetails from "./season-details.svelte";
  import SeasonRow from "./season-row.svelte";
  import { seasonToShow, type Season } from "./seasons";

  let { seasons, today }: { seasons: Season[]; today: string } = $props();

  let chosen = $state.raw<Season | null>(null);

  const picked = $derived(chosen ?? seasonToShow(seasons, today));
</script>

<SeasonDetails season={picked} {today} />
<SeasonRow {seasons} {picked} {today} onpick={(season) => (chosen = season)} />
