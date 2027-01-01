<script lang="ts">
  import { onMount } from "svelte";
  import { refreshSession } from "../accounts";
  import { Alert, Button } from "../design-system";
  import type { Garden } from "./garden";
  import GardenSeasons from "./garden-seasons.svelte";
  import { getSeasons, type GetSeasonsResult } from "./get-seasons";
  import LoadingGardens from "./loading-gardens.svelte";
  import MonthSquares from "./month-squares.svelte";
  import PacketBack from "./packet-back.svelte";

  let { garden }: { garden: Garden } = $props();

  let result = $state.raw<GetSeasonsResult | { status: "loading" }>({ status: "loading" });
  let isRetrying = $state(false);

  onMount(load);

  async function load() {
    result = await getSeasons(garden);

    if (result.status === "signed-out" || result.status === "deleted") refreshSession();
  }

  async function retry() {
    isRetrying = true;
    await load();
    isRetrying = false;
  }
</script>

<PacketBack>
  <h2>{garden.name}</h2>
  {#if result.status === "loaded"}
    <GardenSeasons seasons={result.seasons} today={result.today} />
  {:else}
    <MonthSquares {...garden.growingSeason} />
    {#if result.status === "unavailable"}
      <div class="problem">
        <Alert>We couldn't load your seasons.</Alert>
        <Button type="button" variant="quiet" disabled={isRetrying} onclick={retry}>
          Try again
        </Button>
      </div>
    {:else}
      <LoadingGardens />
    {/if}
  {/if}
</PacketBack>

<style>
  h2 {
    margin: 0;
    font-size: var(--large-font-size);
    overflow-wrap: anywhere;
  }

  .problem {
    display: grid;
    justify-items: center;
    gap: var(--small-space);
    margin-block: auto;
    text-align: center;
  }
</style>
