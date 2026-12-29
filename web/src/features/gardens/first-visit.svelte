<script lang="ts">
  import { tick } from "svelte";
  import { cubicInOut } from "svelte/easing";
  import { Tween, prefersReducedMotion } from "svelte/motion";
  import { refreshSession } from "../accounts";
  import { Button, Card } from "../design-system";
  import FlippingPacket from "./flipping-packet.svelte";
  import type { Garden } from "./garden";
  import NewGardenForm from "./new-garden-form.svelte";
  import PacketFront from "./packet-front.svelte";
  import SignInAgain from "./sign-in-again.svelte";
  import tomatoPlanter from "./tomato-planter.svg";

  const PICTURE_SHAPE = 340 / 471;

  let { oncreated }: { oncreated: (garden: Garden) => void } = $props();

  let page: HTMLElement;
  let welcome: HTMLElement;
  let packet = $state<HTMLElement>();
  let packetPicture = $state<HTMLElement>();

  let isCreating = $state(false);
  let isCancelling = $state(false);
  let signedOutGarden = $state.raw<Garden | null>(null);
  let pageArea = $state.raw({ width: 0, height: 0 });
  let packetArea = $state.raw({ x: 0, y: 0, width: 0, height: 0 });

  const isInstant = prefersReducedMotion.current;
  const shrunk = new Tween(0, { duration: isInstant ? 0 : 650, easing: cubicInOut });
  const turned = new Tween(0, { duration: isInstant ? 0 : 600, easing: cubicInOut });

  const isInPacket = $derived(shrunk.current === 1);
  const wordsOpacity = $derived(isCancelling ? shrunk.current * 20 - 19 : shrunk.current * 3 - 1);

  const pictureScale = $derived.by(() => {
    const onPage = Math.min(pageArea.width, pageArea.height * PICTURE_SHAPE);
    const onPacket = Math.max(packetArea.width, packetArea.height * PICTURE_SHAPE);

    return between(1, onPacket / onPage);
  });

  async function open() {
    isCreating = true;
    await tick();

    measure();
    await shrunk.set(1);
    await turned.set(1, { delay: isInstant ? 0 : 350 });

    packet?.querySelector("input")?.focus();
  }

  async function cancel() {
    if (isCancelling || turned.current < 1) return;

    isCancelling = true;
    await turned.set(0);

    measure();
    await shrunk.set(0);

    isCreating = false;
    isCancelling = false;
    await tick();
    welcome?.querySelector("button")?.focus();
  }

  function staySignedOut(garden: Garden) {
    refreshSession();
    oncreated(garden);
  }

  function measure() {
    if (!packetPicture) return;

    const emptyPageHeight = parseFloat(getComputedStyle(page).minHeight);
    pageArea = { width: page.clientWidth, height: emptyPageHeight };

    const { left, top } = page.getBoundingClientRect();
    const area = packetPicture.getBoundingClientRect();

    packetArea = {
      x: area.left + area.width / 2 - left - pageArea.width / 2,
      y: area.top + area.height / 2 - top - pageArea.height / 2,
      width: area.width,
      height: area.height,
    };
  }

  function between(onPage: number, onPacket: number): number {
    return onPage + (onPacket - onPage) * shrunk.current;
  }

  function trimmed(onPage: number, onPacket: number): string {
    return `${(onPage - between(onPage, onPacket) / pictureScale) / 2}px`;
  }
</script>

<section bind:this={page}>
  {#if isCreating}
    <div class="packet" bind:this={packet} inert={turned.current < 1}>
      <FlippingPacket turned={turned.current}>
        {#snippet front()}
          <PacketFront name="New garden" {wordsOpacity} bind:picture={packetPicture} />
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
  {/if}
  <img
    class:moving={isCreating}
    class:hidden={isInPacket}
    src={tomatoPlanter}
    alt=""
    style:width={isCreating ? `${pageArea.width}px` : null}
    style:height={isCreating ? `${pageArea.height}px` : null}
    style:transform={isCreating
      ? `translate(${between(0, packetArea.x)}px, ${between(0, packetArea.y)}px) scale(${pictureScale})`
      : null}
    style:clip-path={isCreating
      ? `inset(${trimmed(pageArea.height, packetArea.height)} ${trimmed(pageArea.width, packetArea.width)} round calc((var(--card-radius) - var(--chunky-outline)) * ${shrunk.current / pictureScale}))`
      : null}
  />
  <div
    class="welcome"
    class:hidden={isInPacket}
    bind:this={welcome}
    inert={isCreating}
    style:opacity={1 - shrunk.current * 3}
  >
    <Card>
      <h1>Every garden starts somewhere</h1>
      <p>Give yours a name and a growing season.</p>
      <Button type="button" onclick={open}>Create a garden</Button>
    </Card>
  </div>
</section>

<style>
  section {
    position: relative;
    isolation: isolate;
    display: grid;
    place-items: center;
    min-height: calc(100dvh - var(--header-height));
    box-sizing: border-box;
    margin: calc(-1 * var(--large-space));
    padding: var(--large-space);
    overflow: clip;
  }

  .packet,
  .welcome {
    grid-area: 1 / 1;
  }

  .packet {
    width: min(var(--packet-width), 100%);
  }

  .welcome {
    position: relative;
  }

  .hidden {
    visibility: hidden;
  }

  img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }

  .moving {
    will-change: transform, clip-path;
  }

  h1,
  p {
    margin: 0;
  }

  h1 {
    font-size: var(--large-font-size);
  }

  @media (max-width: 35rem) {
    .welcome {
      align-self: start;
    }

    .welcome > :global(div) {
      gap: var(--small-space);
      padding: var(--medium-space);
    }

    h1 {
      font-size: inherit;
    }

    p {
      font-size: var(--small-font-size);
    }
  }
</style>
