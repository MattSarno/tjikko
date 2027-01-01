<script lang="ts">
  import { prefersReducedMotion } from "svelte/motion";
  import AddSeasonPacket from "./add-season-packet.svelte";
  import SeasonPacket from "./season-packet.svelte";
  import type { Season } from "./seasons";

  type Props = {
    seasons: Season[];
    next: Season | null;
    pickedSeason: Season;
    today: string;
    onpick: (season: Season) => void;
    onadd: (season: Season) => void;
  };

  const NEIGHBOR_PEEK = 28;
  const WHEEL_NOTCH = 40;

  let { seasons, next, pickedSeason, today, onpick, onadd }: Props = $props();

  let scroller: HTMLElement;
  let hasOpened = false;

  const newest = $derived(seasons[seasons.length - 1]);
  const scrolling = $derived(next ? seasons : seasons.slice(0, -1));

  $effect(() => {
    const packet = scroller.children[scrolling.findIndex(isPicked)];

    if (packet instanceof HTMLElement) bringIntoView(packet);
    hasOpened = true;
  });

  function isPicked(season: Season): boolean {
    return season.startsOn === pickedSeason.startsOn;
  }

  function bringIntoView(packet: HTMLElement) {
    const left = packet.offsetLeft - NEIGHBOR_PEEK;
    const right = packet.offsetLeft + packet.offsetWidth + NEIGHBOR_PEEK;

    if (left < scroller.scrollLeft) {
      scrollTo(left);
    } else if (right > scroller.scrollLeft + scroller.clientWidth) {
      scrollTo(right - scroller.clientWidth);
    }
  }

  function scrollTo(left: number) {
    const glides = hasOpened && !prefersReducedMotion.current;

    scroller.scrollTo({ left, behavior: glides ? "smooth" : "instant" });
  }

  function scrollWithWheel(event: WheelEvent) {
    const fits = scroller.scrollWidth <= scroller.clientWidth;
    const isSideways = Math.abs(event.deltaX) >= Math.abs(event.deltaY);
    if (fits || isSideways) return;

    event.preventDefault();
    const glides = Math.abs(event.deltaY) > WHEEL_NOTCH && !prefersReducedMotion.current;
    scroller.scrollBy({ left: event.deltaY, behavior: glides ? "smooth" : "instant" });
  }
</script>

{#snippet packet(season: Season)}
  <SeasonPacket {season} {today} isPicked={isPicked(season)} onpick={() => onpick(season)} />
{/snippet}

<div class="row" role="group" aria-label="Seasons">
  <div class="scrolling" bind:this={scroller} onwheel={scrollWithWheel}>
    {#each scrolling as season (season.startsOn)}
      {@render packet(season)}
    {/each}
  </div>
  {#if next}
    {@const season = next}
    <AddSeasonPacket {season} onclick={() => onadd(season)} />
  {:else}
    {@render packet(newest)}
  {/if}
</div>

<style>
  .row,
  .scrolling {
    display: flex;
    gap: 0.125rem;
  }

  .row {
    margin-top: auto;
  }

  .scrolling {
    position: relative;
    min-width: 0;
    overflow: auto hidden;
    scrollbar-width: none;
  }

  .scrolling:empty {
    display: none;
  }
</style>
