<script lang="ts">
  import { tick } from "svelte";
  import { Hint } from "../design-system";
  import type { Garden } from "./garden";
  import GardenFront from "./garden-front.svelte";
  import OpenGarden from "./open-garden.svelte";

  let { garden }: { garden: Garden } = $props();

  let card = $state<HTMLButtonElement>();
  let isOpen = $state(false);

  async function close() {
    isOpen = false;

    await tick();
    card?.focus();
  }
</script>

<section inert={isOpen}>
  <h1>Your gardens</h1>
  <button bind:this={card} class:hidden={isOpen} type="button" onclick={() => (isOpen = true)}>
    <GardenFront {garden} />
  </button>
  <Hint>Saved in this browser.</Hint>
</section>

{#if card && isOpen}
  <OpenGarden {garden} {card} onclose={close} />
{/if}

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

  button {
    width: 14rem;
    padding: 0;
    border: 0;
    border-radius: var(--card-radius);
    background: none;
    font: inherit;
    cursor: pointer;
  }

  button:hover {
    transform: translate(-1px, -1px);
  }

  button:active {
    transform: var(--press-in);
  }

  button:active > :global(.edge) {
    box-shadow: var(--pressed-chunky-shadow);
  }

  .hidden {
    visibility: hidden;
  }
</style>
