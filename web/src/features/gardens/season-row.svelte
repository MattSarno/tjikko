<script lang="ts">
  import { prefersReducedMotion } from "svelte/motion";
  import SeasonPacket from "./season-packet.svelte";
  import type { Season } from "./seasons";

  type Props = {
    seasons: Season[];
    picked: Season;
    today: string;
    onpick: (season: Season) => void;
  };

  const NEIGHBOR_PEEK = 28;
  const WHEEL_NOTCH = 40;

  let { seasons, picked, today, onpick }: Props = $props();

  let scroller: HTMLElement;
  let hasOpened = false;

  const earlier = $derived(seasons.slice(0, -1));
  const newest = $derived(seasons[seasons.length - 1]);

  $effect(() => {
    const packet = scroller.children[earlier.indexOf(picked)];

    if (packet instanceof HTMLElement) bringIntoView(packet);
    hasOpened = true;
  });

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
  <SeasonPacket {season} {today} isPicked={season === picked} onpick={() => onpick(season)} />
{/snippet}

<div class="row" role="group" aria-label="Seasons">
  <div class="earlier" bind:this={scroller} onwheel={scrollWithWheel}>
    {#each earlier as season (season.startsOn)}
      {@render packet(season)}
    {/each}
  </div>
  {@render packet(newest)}
</div>

<style>
  .row,
  .earlier {
    display: flex;
    gap: 0.375rem;
  }

  .row {
    margin-top: auto;
  }

  .earlier {
    position: relative;
    min-width: 0;
    overflow: auto hidden;
    scrollbar-width: none;
  }

  .earlier:empty {
    display: none;
  }
</style>
