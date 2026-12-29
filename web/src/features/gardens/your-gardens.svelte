<script lang="ts">
  import { onMount, tick } from "svelte";
  import { isInAccount, type Garden } from "./garden";
  import GardenFront from "./garden-front.svelte";
  import GardensCard from "./gardens-card.svelte";
  import OpenGarden from "./open-garden.svelte";

  const TILT = -4;

  let { garden, isNew }: { garden: Garden; isNew: boolean } = $props();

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
  <GardensCard>
    {#snippet heading()}
      <h1>Your gardens</h1>
      <p>{isInAccount(garden) ? "Saved to your account" : "Saved in this browser"}</p>
    {/snippet}
    <button
      bind:this={card}
      class:hidden={isOpen}
      type="button"
      style:rotate="{TILT}deg"
      onclick={() => (isOpen = true)}
    >
      <GardenFront {garden} />
    </button>
  </GardensCard>
</section>

{#if card && isOpen}
  <OpenGarden {garden} {card} tilt={TILT} onclose={close} />
{/if}

<style>
  h1 {
    width: min-content;
    margin: 0;
    font-size: var(--huge-font-size);
    font-weight: var(--extra-bold);
    line-height: 1.05;
  }

  p {
    width: fit-content;
    margin: var(--medium-space) 0 0;
    padding: 0.25rem 0.75rem;
    border: var(--chunky-outline) solid var(--ink);
    border-radius: var(--pill-radius);
    background: var(--surface);
    box-shadow: var(--small-chunky-shadow);
    font-size: var(--small-font-size);
    font-weight: var(--bold);
    rotate: -3deg;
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
    outline: none;
  }

  button:focus-visible > :global(.edge) {
    outline: var(--chunky-focus);
    outline-color: var(--accent-hover);
    outline-offset: calc(-1 * var(--chunky-outline));
    box-shadow: var(--big-chunky-shadow);
    transform: var(--lift);
  }

  @media (hover: hover) {
    button:hover > :global(.edge) {
      box-shadow: var(--big-chunky-shadow);
      transform: var(--lift);
    }
  }

  button:active {
    transform: var(--press-in);
  }

  button:active > :global(.edge) {
    box-shadow: var(--pressed-chunky-shadow);
    transform: none;
  }

  .hidden {
    visibility: hidden;
  }

  @media (max-width: 84rem) {
    h1 {
      width: auto;
    }
  }

  @media (max-width: 35rem) {
    p {
      margin-inline: auto;
    }
  }
</style>
