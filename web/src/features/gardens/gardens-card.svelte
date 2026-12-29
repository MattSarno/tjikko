<script lang="ts">
  import type { Snippet } from "svelte";
  import { Tile } from "../design-system";
  import plant from "./potted-plant.svg";
  import seeds from "./seeds.svg";
  import trowel from "./trowel.svg";

  let { heading, children }: { heading?: Snippet; children: Snippet } = $props();
</script>

<div class="card" class:with-heading={heading}>
  <div class="spot trowel"><Tile picture={trowel} color="var(--sun)" pictureTilt={45} /></div>
  <div class="spot plant"><Tile picture={plant} color="var(--sky)" /></div>
  <div class="spot seeds"><Tile picture={seeds} color="var(--leaf)" /></div>
  {#if heading}
    <div class="heading">{@render heading()}</div>
  {/if}
  {@render children()}
</div>

<style>
  .card {
    position: relative;
    isolation: isolate;
    box-sizing: border-box;
    display: grid;
    place-items: center;
    gap: 3.5rem 2.5rem;
    width: min(60rem + (100% - 60rem) * 2 / 3, 100%);
    min-height: calc(100dvh - var(--header-height) - 2.5 * var(--large-space));
    margin: calc(var(--large-space) / 2) auto 0;
    padding: 2.5rem;
    border: var(--chunky-outline) solid var(--ink);
    border-radius: var(--big-card-radius);
    background: var(--warm-surface);
    box-shadow: var(--big-chunky-shadow);
  }

  .with-heading {
    grid-template-columns: auto 1fr;
  }

  .heading {
    place-self: start;
  }

  .heading > :global(h1) {
    margin: 0;
    font-size: var(--huge-font-size);
    font-weight: var(--extra-bold);
    line-height: 1.05;
  }

  .spot {
    position: absolute;
    z-index: -1;
    width: 5.5rem;
  }

  .trowel {
    top: -1.25rem;
    right: -1.1rem;
    rotate: 9deg;
  }

  .plant {
    bottom: 24%;
    left: -1.25rem;
    rotate: -8deg;
  }

  .seeds {
    right: -1.25rem;
    bottom: 9%;
    rotate: 6deg;
  }

  @media (max-width: 84rem) {
    .with-heading {
      grid-template-rows: auto 1fr;
      grid-template-columns: none;
    }
  }

  @media (max-width: 45rem) {
    .card {
      padding-top: 3.5rem;
      padding-bottom: 7rem;
    }

    .spot {
      width: 4rem;
    }

    .trowel {
      top: -1rem;
      right: -1rem;
    }

    .plant {
      bottom: 1.75rem;
      left: -1rem;
    }

    .seeds {
      right: -1rem;
      bottom: -0.5rem;
    }
  }

  @media (max-width: 35rem) {
    .card {
      padding-inline: var(--large-space);
    }

    .heading {
      justify-self: center;
      text-align: center;
    }
  }
</style>
