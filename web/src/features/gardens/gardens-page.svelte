<script lang="ts">
  import FirstVisit from "./first-visit.svelte";
  import type { Garden } from "./garden";
  import { savedGarden } from "./saved-garden";
  import YourGardens from "./your-gardens.svelte";

  let saved = $state.raw(savedGarden());
  let isNew = $state(false);

  function showNewGarden(garden: Garden) {
    saved = { status: "found", garden };
    isNew = true;
  }
</script>

<svelte:window onstorage={() => (saved = savedGarden())} />

{#if saved.status === "found"}
  <YourGardens garden={saved.garden} {isNew} />
{:else}
  <FirstVisit oncreated={showNewGarden} />
{/if}
