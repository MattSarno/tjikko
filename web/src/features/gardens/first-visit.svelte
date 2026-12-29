<script lang="ts">
  import { tick } from "svelte";
  import { cubicInOut } from "svelte/easing";
  import { Tween, prefersReducedMotion } from "svelte/motion";
  import { refreshSession } from "../accounts";
  import { Button } from "../design-system";
  import FlippingPacket from "./flipping-packet.svelte";
  import type { Garden } from "./garden";
  import GardensCard from "./gardens-card.svelte";
  import NewGardenForm from "./new-garden-form.svelte";
  import PacketEdge from "./packet-edge.svelte";
  import PacketFront from "./packet-front.svelte";
  import SignInAgain from "./sign-in-again.svelte";
  import tomatoPlanter from "./tomato-planter.svg";

  const PICTURE_SHAPE = 340 / 471;
  const PICTURE_TILT = 3;

  type Size = { width: number; height: number };

  let { oncreated }: { oncreated: (garden: Garden) => void } = $props();

  let picture: HTMLElement;
  let pictureInside: HTMLElement;
  let packet = $state<HTMLElement>();
  let packetPicture = $state<HTMLElement>();

  let isCreating = $state(false);
  let isCancelling = $state(false);
  let signedOutGarden = $state.raw<Garden | null>(null);

  let start = $state.raw({ x: 0, y: 0, outside: size(), inside: size() });
  let end = $state.raw({ outside: size(), inside: size() });

  const isInstant = prefersReducedMotion.current;
  const moved = new Tween(0, { duration: isInstant ? 0 : 650, easing: cubicInOut });
  const turned = new Tween(0, { duration: isInstant ? 0 : 600, easing: cubicInOut });

  const isInPacket = $derived(moved.current === 1);
  const wordsOpacity = $derived(isCancelling ? moved.current * 20 - 19 : moved.current * 3 - 1);

  const pictureScale = $derived.by(() => {
    const atStart = Math.min(start.inside.width, start.inside.height * PICTURE_SHAPE);
    const atEnd = Math.max(end.inside.width, end.inside.height * PICTURE_SHAPE);

    return between(1, atEnd / atStart);
  });

  async function open() {
    isCreating = true;
    await tick();

    measure();
    await moved.set(1);
    await turned.set(1, { delay: isInstant ? 0 : 350 });

    packet?.querySelector("input")?.focus();
  }

  async function cancel() {
    if (isCancelling || turned.current < 1) return;

    isCancelling = true;
    await turned.set(0);

    measure();
    await moved.set(0);

    isCreating = false;
    isCancelling = false;
    await tick();
    picture?.querySelector("button")?.focus();
  }

  function staySignedOut(garden: Garden) {
    refreshSession();
    oncreated(garden);
  }

  function measure() {
    if (!packet || !packetPicture) return;

    const from = center(picture);
    const to = center(packet);

    start = {
      x: from.x - to.x,
      y: from.y - to.y,
      outside: size(picture),
      inside: size(pictureInside),
    };
    end = { outside: size(packet), inside: size(packetPicture) };
  }

  function center(element: HTMLElement) {
    const { left, top, width, height } = element.getBoundingClientRect();

    return { x: left + width / 2, y: top + height / 2 };
  }

  function size(element?: HTMLElement): Size {
    return { width: element?.offsetWidth ?? 0, height: element?.offsetHeight ?? 0 };
  }

  function between(atStart: number, atEnd: number): number {
    return atStart + (atEnd - atStart) * moved.current;
  }

  function trimmed(atStart: number, atEnd: number): string {
    return `${(atStart - between(atStart, atEnd) / pictureScale) / 2}px`;
  }
</script>

{#snippet sign()}
  <Button type="button" onclick={open}>Create a garden</Button>
{/snippet}

<section inert={isCreating}>
  <GardensCard>
    {#snippet heading()}
      <h1>Every garden starts somewhere</h1>
      <p>Give yours a name and a growing season.</p>
    {/snippet}
    <div
      class="picture"
      class:hidden={isCreating}
      bind:this={picture}
      style:rotate="{PICTURE_TILT}deg"
    >
      <PacketEdge>
        <div class="inside" bind:this={pictureInside}><img src={tomatoPlanter} alt="" /></div>
      </PacketEdge>
      <div class="sign">{@render sign()}</div>
    </div>
  </GardensCard>
</section>

{#if isCreating}
  <div
    class="new-garden"
    class:moving={!isInPacket}
    style:background="color-mix(in srgb, var(--background) {moved.current * 100}%, transparent)"
  >
    <div class="place">
      <div
        class="packet"
        class:hidden={!isInPacket}
        bind:this={packet}
        inert={turned.current < 1}
      >
        <FlippingPacket turned={turned.current}>
          {#snippet front()}
            <PacketFront name="New garden" bind:picture={packetPicture} />
          {/snippet}
          {#snippet back()}
            {#if signedOutGarden}
              {@const garden = signedOutGarden}
              <SignInAgain {garden} onnotnow={() => staySignedOut(garden)} />
            {:else}
              <NewGardenForm
                {oncreated}
                onsignedout={(garden) => (signedOutGarden = garden)}
                oncancel={cancel}
              />
            {/if}
          {/snippet}
        </FlippingPacket>
      </div>
      {#if !isInPacket}
        <div
          class="moving-packet"
          inert
          style:width="{between(start.outside.width, end.outside.width)}px"
          style:height="{between(start.outside.height, end.outside.height)}px"
          style:transform="translate(-50%, -50%) translate({between(start.x, 0)}px, {between(
            start.y,
            0,
          )}px) rotate({between(PICTURE_TILT, 0)}deg)"
          style:--card-radius="{between(2, 1)}rem"
        >
          <PacketFront name="New garden" {wordsOpacity} />
          <img
            src={tomatoPlanter}
            alt=""
            style:width="{start.inside.width}px"
            style:height="{start.inside.height}px"
            style:transform="translate(-50%, -50%) scale({pictureScale})"
            style:clip-path="inset({trimmed(start.inside.height, end.inside.height)} {trimmed(
              start.inside.width,
              end.inside.width,
            )} round calc((var(--card-radius) - var(--chunky-outline)) / {pictureScale}))"
          />
          <div class="sign" style:opacity={1 - moved.current * 3}>{@render sign()}</div>
        </div>
      {/if}
    </div>
  </div>
{/if}

<style>
  :global(html:has(.new-garden)) {
    overflow: hidden;
  }

  h1 {
    max-width: 28rem;
  }

  p {
    margin: var(--large-space) 0 0;
    font-size: var(--large-font-size);
  }

  .picture {
    --card-radius: var(--big-card-radius);

    position: relative;
    width: min(30rem, 100%);
    aspect-ratio: 4 / 3;
  }

  .picture > :global(.edge) {
    position: absolute;
    inset: 0;
  }

  .inside {
    position: relative;
    overflow: hidden;
  }

  .inside img {
    position: absolute;
    width: 100%;
    height: 100%;
  }

  .sign {
    position: absolute;
    z-index: 2;
    top: 1.5rem;
    left: 50%;
    translate: -50% 0;
    white-space: nowrap;
  }

  .hidden {
    visibility: hidden;
  }

  .new-garden {
    position: fixed;
    inset: 0;
    display: grid;
    grid-template-rows: 1fr auto 1fr;
    padding: var(--medium-space);
    padding-top: calc(var(--header-height) + var(--medium-space));
    scroll-padding-top: calc(var(--header-height) + var(--small-space));
    overflow: auto;
  }

  .moving {
    overflow: hidden;
  }

  .place {
    position: relative;
    grid-row: 2;
    justify-self: center;
    width: min(var(--packet-width), 100%);
  }

  .moving-packet {
    position: absolute;
    top: 50%;
    left: 50%;
    will-change: transform;
  }

  .moving-packet > img {
    position: absolute;
    top: 50%;
    left: 50%;
    will-change: transform, clip-path;
  }

  .moving-packet :global(.front > img) {
    visibility: hidden;
  }

  @media (max-width: 84rem) {
    h1 {
      max-width: none;
    }
  }

  @media (max-width: 45rem) {
    .picture {
      align-self: start;
      margin-top: -1.75rem;
    }
  }

  @media (max-width: 35rem) {
    p {
      margin-top: var(--medium-space);
      font-size: inherit;
    }

    .picture {
      aspect-ratio: 1;
    }
  }
</style>
