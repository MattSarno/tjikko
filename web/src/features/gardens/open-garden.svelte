<script lang="ts">
  import ArrowLeft from "@lucide/svelte/icons/arrow-left";
  import { onMount, untrack } from "svelte";
  import { cubicInOut } from "svelte/easing";
  import { Tween, prefersReducedMotion } from "svelte/motion";
  import { fade } from "svelte/transition";
  import { Button } from "../design-system";
  import DeleteButton from "./delete-button.svelte";
  import type { DeleteResult } from "./delete-garden";
  import DeletePopup from "./delete-popup.svelte";
  import FlippingPacket from "./flipping-packet.svelte";
  import type { Garden } from "./garden";
  import GardenBack from "./garden-back.svelte";
  import GardenFront from "./garden-front.svelte";
  import { pressedEscape } from "./pressed-escape";

  type Props = {
    garden: Garden;
    card: HTMLElement;
    tilt: number;
    isNew: boolean;
    ondelete: (garden: Garden, typedName: string) => Promise<DeleteResult>;
    onclose: () => void;
  };

  let { garden, card, tilt, isNew, ondelete, onclose }: Props = $props();

  let page: HTMLElement;
  let place: HTMLElement;
  let isClosing = false;

  let fromCard = $state.raw({ x: 0, y: 0, width: 0 });
  let fullWidth = $state(0);
  let isDeleting = $state(false);

  const turned = new Tween(untrack(() => (isNew ? 1 : 0)), {
    duration: prefersReducedMotion.current ? 0 : 700,
    easing: cubicInOut,
  });
  const grown = $derived(Math.min(turned.current * 2, 1));
  const isGrowing = $derived(grown < 1);
  const isFlipped = $derived(turned.current === 1);

  onMount(() => {
    measure();
    page.focus();

    if (isNew) close();
    else turned.set(1);
  });

  function measure() {
    const cardArea = card.getBoundingClientRect();
    const placeArea = place.getBoundingClientRect();

    fromCard = {
      x: cardArea.left + (cardArea.width - card.offsetWidth) / 2 - placeArea.left,
      y: cardArea.top + (cardArea.height - card.offsetHeight) / 2 - placeArea.top,
      width: card.offsetWidth,
    };
    fullWidth = placeArea.width;
  }

  function between(start: number, end: number): number {
    return start + (end - start) * grown;
  }

  async function close() {
    if (isClosing) return;
    isClosing = true;

    measure();
    await turned.set(0);
    onclose();
  }

  function closeWithEscape(event: KeyboardEvent) {
    if (pressedEscape(event)) close();
  }
</script>

<svelte:window onkeydown={closeWithEscape} />

<section
  bind:this={page}
  class="open-garden"
  class:growing={isGrowing}
  tabindex="-1"
  aria-label={garden.name}
  style:background="color-mix(in srgb, var(--background) {grown * 100}%, transparent)"
>
  <div class="back" class:hidden={isGrowing || isNew} style:opacity={turned.current * 2 - 1}>
    <Button type="button" variant="quiet" onclick={close}>
      <span><ArrowLeft size="1em" aria-hidden="true" /> Back</span>
    </Button>
  </div>
  <div class="place" bind:this={place}>
    <div
      class="packet"
      style:width={isGrowing ? `${between(fromCard.width, fullWidth)}px` : null}
      style:transform={isGrowing
        ? `translate(${between(fromCard.x, 0)}px, ${between(fromCard.y, 0)}px) rotate(${between(tilt, 0)}deg)`
        : null}
    >
      <FlippingPacket turned={turned.current}>
        {#snippet front()}
          <GardenFront {garden} />
        {/snippet}
        {#snippet back()}
          <div class="garden-back"><GardenBack {garden} /></div>
        {/snippet}
      </FlippingPacket>
    </div>
    {#if isFlipped && !isNew}
      <div class="delete" in:fade={{ duration: 200 }}>
        <DeleteButton onclick={() => (isDeleting = true)} />
      </div>
    {/if}
  </div>
</section>

{#if isDeleting}
  <DeletePopup
    {garden}
    ondelete={(typedName) => ondelete(garden, typedName)}
    onclose={() => (isDeleting = false)}
  />
{/if}

<style>
  :global(html:has(.open-garden)) {
    overflow: hidden;
  }

  section {
    position: fixed;
    inset: 0;
    display: grid;
    grid-template-rows: 1fr auto 1fr;
    gap: var(--small-space);
    padding: var(--medium-space);
    padding-top: calc(var(--header-height) + var(--medium-space));
    scroll-padding-top: calc(var(--header-height) + var(--small-space));
    overflow: auto;
  }

  section:focus {
    outline: none;
  }

  .hidden {
    visibility: hidden;
  }

  .back span {
    display: flex;
    align-items: center;
    gap: var(--small-space);
  }

  .place {
    position: relative;
    justify-self: center;
    width: min(
      var(--packet-width),
      100%,
      max(
        var(--small-packet-width),
        (100dvh - var(--header-height) - 8.5rem) * var(--packet-shape)
      )
    );
    aspect-ratio: var(--packet-shape);
  }

  .delete {
    position: absolute;
    top: -0.875rem;
    right: -0.75rem;
    font-size: var(--small-font-size);
  }

  .growing {
    overflow: hidden;
  }

  .growing .packet {
    position: absolute;
  }

  .garden-back {
    height: 100%;
  }

  .growing .garden-back {
    contain: size;
  }
</style>
