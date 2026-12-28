<script lang="ts">
  import PacketEdge from "./packet-edge.svelte";
  import tomatoPlanter from "./tomato-planter.svg";

  type Props = {
    name: string;
    season?: string;
    wordsOpacity?: number;
    picture?: HTMLElement;
  };

  let { name, season, wordsOpacity = 1, picture = $bindable() }: Props = $props();
</script>

<PacketEdge>
  <span class="front">
    <img bind:this={picture} src={tomatoPlanter} alt="" />
    <span class="words" style:opacity={wordsOpacity}>
      <span class="name">{name}</span>
      <span class="season">{season}</span>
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
    z-index: 1;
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
