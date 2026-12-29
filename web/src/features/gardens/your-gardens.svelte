<script lang="ts">
  import { onMount, tick } from "svelte";
  import { Card, Hint } from "../design-system";
  import type { Garden } from "./garden";
  import GardenFront from "./garden-front.svelte";
  import type { SavedIn } from "./garden-to-show";
  import OpenGarden from "./open-garden.svelte";
  import PottingBench from "./potting-bench.svelte";

  type Props = { garden: Garden; savedIn: SavedIn; isNew: boolean };

  const TILT = -4;

  let { garden, savedIn, isNew }: Props = $props();

  let card = $state<HTMLButtonElement>();
  let isOpen = $state(false);

  onMount(() => {
    if (isNew) card?.focus();
  });

  async function close() {
    isOpen = false;

    await tick();
    card?.focus();
  }
</script>

<section inert={isOpen}>
  <PottingBench>
    <div class="label">
      <Card>
        <div>
          <h1>Your gardens</h1>
          <Hint>{savedIn === "account" ? "Saved to your account." : "Saved in this browser."}</Hint>
        </div>
      </Card>
    </div>
    <button
      bind:this={card}
      class:hidden={isOpen}
      type="button"
      style:rotate="{TILT}deg"
      onclick={() => (isOpen = true)}
    >
      <GardenFront {garden} />
    </button>
  </PottingBench>
</section>

{#if card && isOpen}
  <OpenGarden {garden} {card} tilt={TILT} onclose={close} />
{/if}

<style>
  .label {
    rotate: -1.5deg;
    text-align: center;
  }

  h1 {
    margin: 0;
    font-size: var(--large-font-size);
  }

  button {
    width: var(--small-packet-width);
    padding: 0;
    border: 0;
    border-radius: var(--card-radius);
    background: none;
    font: inherit;
    cursor: pointer;
  }

  button:focus-visible {
    outline: var(--chunky-focus);
    outline-color: var(--on-banner);
    outline-offset: calc(-1 * var(--chunky-outline));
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
