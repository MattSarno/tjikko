<script lang="ts">
  import { Hint } from "../design-system";
  import type { Garden } from "./garden";
  import GardenFront from "./garden-front.svelte";

  let { garden }: { garden: Garden } = $props();
</script>

<section>
  <h1>Your gardens</h1>
  <div><GardenFront {garden} /></div>
  <Hint>Saved in this browser.</Hint>
</section>

<style>
  section {
    display: grid;
    gap: var(--large-space);
    max-width: 57rem;
    margin: 0 auto;
  }

  h1 {
    margin: 0;
  }

  div {
    width: 14rem;
  }
</style>
