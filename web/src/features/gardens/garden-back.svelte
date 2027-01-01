<script lang="ts">
  import { onMount } from "svelte";
  import { refreshSession } from "../accounts";
  import { Alert, Button } from "../design-system";
  import AddSeasonPopup from "./add-season-popup.svelte";
  import { addSeason } from "./add-season";
  import { monthDayOf, readableDate } from "./calendar";
  import type { Garden } from "./garden";
  import { getSeasons, type GetSeasonsResult } from "./get-seasons";
  import LoadingGardens from "./loading-gardens.svelte";
  import MonthSquares from "./month-squares.svelte";
  import PacketBack from "./packet-back.svelte";
  import SeasonRow from "./season-row.svelte";
  import SeasonTitle from "./season-title.svelte";
  import { isOnCalendar, seasonToShow, type Season } from "./seasons";

  let { garden }: { garden: Garden } = $props();

  let result = $state.raw<GetSeasonsResult | { status: "loading" }>({ status: "loading" });
  let isRetrying = $state(false);
  let chosen = $state.raw<Season | null>(null);
  let adding = $state.raw<Season | null>(null);

  const crossesNewYear = $derived(garden.growingSeason.start > garden.growingSeason.end);
  const loadedData = $derived.by(() => {
    if (result.status !== "loaded") return null;

    const { seasons, next, today } = result;
    return { seasons, next, today, pickedSeason: chosen ?? seasonToShow(seasons, today) };
  });
  const todaysMarker = $derived(
    loadedData && isOnCalendar(loadedData.today, loadedData.pickedSeason)
      ? monthDayOf(loadedData.today)
      : null,
  );

  onMount(load);

  async function load() {
    result = await getSeasons(garden);

    if (result.status === "signed-out" || result.status === "deleted") refreshSession();
  }

  async function add(season: Season) {
    const added = await addSeason(garden, season);

    if (added.status === "added") {
      result = { ...added, status: "loaded" };
      chosen = season;
    }
    if (added.status === "signed-out" || added.status === "deleted") refreshSession();

    return added.status;
  }

  async function retry() {
    isRetrying = true;
    await load();
    isRetrying = false;
  }
</script>

<PacketBack>
  <h2>{garden.name}</h2>
  <div class="title" class:two-years={crossesNewYear}>
    {#if loadedData}
      <SeasonTitle season={loadedData.pickedSeason} today={loadedData.today} />
    {/if}
  </div>
  <div class="months">
    <MonthSquares {...garden.growingSeason} today={todaysMarker} />
  </div>
  <p>
    {#if loadedData}
      {@const { startsOn, endsOn } = loadedData.pickedSeason}
      {readableDate(startsOn)} to {readableDate(endsOn)}
    {/if}
  </p>
  {#if loadedData}
    <SeasonRow
      {...loadedData}
      onpick={(season) => (chosen = season)}
      onadd={(season) => (adding = season)}
    />
  {:else if result.status === "unavailable"}
    <div class="problem">
      <Alert>We couldn't load your seasons.</Alert>
      <Button type="button" variant="quiet" disabled={isRetrying} onclick={retry}>
        Try again
      </Button>
    </div>
  {:else}
    <LoadingGardens />
  {/if}
</PacketBack>

{#if adding}
  {@const season = adding}
  <AddSeasonPopup {season} onadd={() => add(season)} onclose={() => (adding = null)} />
{/if}

<style>
  h2 {
    margin: 0;
    font-size: var(--large-font-size);
    overflow-wrap: anywhere;
  }

  .title {
    min-height: var(--big-font-size);
  }

  .two-years {
    min-height: calc(
      var(--big-font-size) + 0.25rem + 1.5 * var(--small-font-size) + 2 * var(--chunky-outline)
    );
  }

  .months {
    padding-top: 1.25rem;
  }

  p {
    min-height: 1lh;
    margin: 0;
    font-size: var(--small-font-size);
  }

  .problem {
    display: grid;
    justify-items: center;
    gap: var(--small-space);
    margin-block: auto;
    text-align: center;
  }
</style>
