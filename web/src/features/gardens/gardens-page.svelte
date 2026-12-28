<script lang="ts">
  import FirstVisit from "./first-visit.svelte";
  import { savedGarden } from "./saved-garden";
  import YourGardens from "./your-gardens.svelte";

  let saved = $state.raw(savedGarden());
</script>

<svelte:window onstorage={() => (saved = savedGarden())} />

{#if saved.status === "found"}
  <YourGardens garden={saved.garden} />
{:else}
  <FirstVisit oncreated={(garden) => (saved = { status: "found", garden })} />
{/if}
