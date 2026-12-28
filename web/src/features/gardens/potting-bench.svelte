<script lang="ts">
  import type { Snippet } from "svelte";
  import plant from "./potted-plant.svg";
  import seeds from "./seeds.svg";
  import trowel from "./trowel.svg";
  import WoodenTable from "./wooden-table.svelte";

  let { children }: { children: Snippet } = $props();
</script>

<div class="bench">
  <div class="scenery">
    <WoodenTable />
    <img class="plant" src={plant} alt="" />
    <img class="trowel" src={trowel} alt="" />
    <img class="seeds" src={seeds} alt="" />
  </div>
  {@render children()}
</div>

<style>
  .bench {
    position: relative;
    isolation: isolate;
    box-sizing: border-box;
    display: grid;
    place-content: center;
    justify-items: center;
    gap: var(--large-space);
    min-height: calc(100dvh - var(--header-height) - 2 * var(--large-space));
    padding: var(--large-space);
  }

  .scenery {
    position: absolute;
    inset: 0;
    z-index: -1;
  }

  img {
    position: absolute;
  }

  .plant {
    bottom: 6%;
    left: 4%;
    width: 13rem;
  }

  .trowel {
    top: 14%;
    right: 7%;
    width: 7rem;
    rotate: 24deg;
  }

  .seeds {
    right: 18%;
    bottom: 8%;
    width: 9rem;
  }

  @media (max-width: 60rem) {
    .plant {
      bottom: 2%;
      width: 7rem;
    }

    .trowel {
      top: 4%;
      width: 4rem;
    }

    .seeds {
      display: none;
    }
  }
</style>
