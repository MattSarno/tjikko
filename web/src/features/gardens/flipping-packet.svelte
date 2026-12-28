<script lang="ts">
  import type { Snippet } from "svelte";

  type Props = { turned: number; front: Snippet; back: Snippet };

  let { turned, front, back }: Props = $props();

  const showsFront = $derived(turned < 0.5);
  const angle = $derived(showsFront ? turned * 180 : turned * 180 - 180);
</script>

<div
  class="packet"
  style:transform={angle === 0 ? null : `perspective(75rem) rotateY(${angle}deg)`}
>
  <div class:hidden={!showsFront}>{@render front()}</div>
  <div class:hidden={showsFront}>{@render back()}</div>
</div>

<style>
  .packet {
    display: grid;
  }

  .packet > div {
    grid-area: 1 / 1;
    min-width: 0;
  }

  .hidden {
    visibility: hidden;
  }
</style>
