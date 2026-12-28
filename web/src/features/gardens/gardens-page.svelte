<script lang="ts">
  import FirstVisit from "./first-visit.svelte";
  import NewGardenForm from "./new-garden-form.svelte";
  import { savedGarden } from "./saved-garden";
  import YourGardens from "./your-gardens.svelte";

  let saved = $state.raw(savedGarden());
  let isCreating = $state(false);
</script>

{#if saved.status === "found"}
  <YourGardens garden={saved.garden} />
{:else if isCreating}
  <div>
    <NewGardenForm
      oncreated={(garden) => (saved = { status: "found", garden })}
      oncancel={() => (isCreating = false)}
    />
  </div>
{:else}
  <FirstVisit oncreate={() => (isCreating = true)} />
{/if}

<style>
  div {
    display: grid;
    grid-template-columns: min(21rem, 100%);
    place-content: center;
    min-height: calc(100dvh - var(--header-height) - 2 * var(--large-space));
  }
</style>
