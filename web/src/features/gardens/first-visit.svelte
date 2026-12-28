<script lang="ts">
  import { tick } from "svelte";
  import { cubicInOut } from "svelte/easing";
  import { Tween, prefersReducedMotion } from "svelte/motion";
  import { Button, Card } from "../design-system";
  import FlippingPacket from "./flipping-packet.svelte";
  import type { Garden } from "./garden";
  import NewGardenForm from "./new-garden-form.svelte";
  import PacketFront from "./packet-front.svelte";
  import tomatoPlanter from "./tomato-planter.svg";

  let { oncreated }: { oncreated: (garden: Garden) => void } = $props();

  let page: HTMLElement;
  let welcome: HTMLElement;
  let packet = $state<HTMLElement>();
  let packetPicture = $state<HTMLElement>();

  let isCreating = $state(false);
  let isCancelling = $state(false);
  let packetArea = $state.raw({ x: 0, y: 0, width: 0, height: 0 });

  const isInstant = prefersReducedMotion.current;
  const shrunk = new Tween(0, { duration: isInstant ? 0 : 650, easing: cubicInOut });
  const turned = new Tween(0, { duration: isInstant ? 0 : 600, easing: cubicInOut });

  const isInPacket = $derived(shrunk.current === 1);
  const wordsOpacity = $derived(isCancelling ? shrunk.current * 20 - 19 : shrunk.current * 3 - 1);

  async function open() {
    isCreating = true;
    await tick();

    measurePacket();
    await shrunk.set(1);
    await turned.set(1, { delay: isInstant ? 0 : 350 });

    packet?.querySelector("input")?.focus();
  }

  async function cancel() {
    isCancelling = true;
    await turned.set(0);

    measurePacket();
    await shrunk.set(0);

    isCreating = false;
    isCancelling = false;
    await tick();
    welcome?.querySelector("button")?.focus();
  }

  function measurePacket() {
    if (!packetPicture) return;

    const pageArea = page.getBoundingClientRect();
    const { left, top, width, height } = packetPicture.getBoundingClientRect();

    packetArea = { x: left - pageArea.left, y: top - pageArea.top, width, height };
  }

  function shrinkTo(size: number): string {
    return `calc(${(1 - shrunk.current) * 100}% + ${size * shrunk.current}px)`;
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
          <NewGardenForm {oncreated} oncancel={cancel} />
        {/snippet}
      </FlippingPacket>
    </div>
  {/if}
  <img
    class:hidden={isInPacket}
    src={tomatoPlanter}
    alt=""
    style:left="{packetArea.x * shrunk.current}px"
    style:top="{packetArea.y * shrunk.current}px"
    style:width={shrinkTo(packetArea.width)}
    style:height={shrinkTo(packetArea.height)}
    style:border-radius="calc((var(--card-radius) - var(--chunky-outline)) * {shrunk.current})"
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
  }

  h1,
  p {
    margin: 0;
  }

  h1 {
    font-size: var(--large-font-size);
  }
</style>
