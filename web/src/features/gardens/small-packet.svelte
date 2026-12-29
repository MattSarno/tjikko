<script lang="ts">
  import type { Snippet } from "svelte";
  import type { Garden } from "./garden";
  import GardenFront from "./garden-front.svelte";

  type Props = {
    garden: Garden;
    tilt: number;
    isOpen: boolean;
    card: HTMLButtonElement | null | undefined;
    onopen: () => void;
    note?: Snippet;
  };

  let { garden, tilt, isOpen, card = $bindable(), onopen, note }: Props = $props();
</script>

<div class="packet" class:hidden={isOpen}>
  <button bind:this={card} type="button" style:rotate="{tilt}deg" onclick={onopen}>
    <GardenFront {garden} />
  </button>
  {#if note}
    <div class="tilted" style:rotate="{tilt}deg">
      <div class="note">{@render note()}</div>
    </div>
  {/if}
</div>

<style>
  .packet {
    position: relative;
    width: var(--small-packet-width);
  }

  button {
    display: block;
    width: 100%;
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

  .tilted {
    position: absolute;
    inset: 0;
    pointer-events: none;
  }

  .note {
    position: absolute;
    bottom: 0;
    left: 50%;
    translate: -50% 50%;
    pointer-events: auto;
  }

  button:focus-visible + .tilted {
    transform: var(--lift);
  }

  @media (hover: hover) {
    button:hover + .tilted {
      transform: var(--lift);
    }
  }

  button:active + .tilted {
    transform: var(--press-in);
  }
</style>
