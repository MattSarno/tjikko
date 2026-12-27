<script lang="ts">
  import { readableMonthDay } from "./calendar";
  import type { Garden } from "./garden";
  import PacketEdge from "./packet-edge.svelte";
  import picture from "./tomato-planter.svg";

  let { garden }: { garden: Garden } = $props();

  const { start, end } = $derived(garden.growingSeason);
</script>

<PacketEdge>
  <span class="front">
    <img src={picture} alt="" />
    <span class="words">
      <span class="name">{garden.name}</span>
      <span class="season">{readableMonthDay(start)} to {readableMonthDay(end)}</span>
    </span>
  </span>
</PacketEdge>

<style>
  .front {
    position: relative;
    display: block;
    padding: var(--medium-space);
    overflow: hidden;
    text-align: center;
  }

  img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    border-radius: inherit;
  }

  .words {
    position: relative;
    display: grid;
    color-scheme: light;
    color: var(--text);
  }

  .name {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 4;
    line-clamp: 4;
    overflow: hidden;
    font-size: var(--large-font-size);
    font-weight: var(--bold);
    overflow-wrap: anywhere;
  }

  .season {
    font-size: var(--small-font-size);
  }
</style>
