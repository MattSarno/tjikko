<script lang="ts">
  import { tick, untrack } from "svelte";
  import type { BrowserGardenProblem } from "./browser-garden-problem";
  import type { DeleteResult } from "./delete-garden";
  import { isSameGarden, isSavedToAccount, type Garden } from "./garden";
  import GardenNote from "./garden-note.svelte";
  import GardensCard from "./gardens-card.svelte";
  import OpenGarden from "./open-garden.svelte";
  import SmallPacket from "./small-packet.svelte";

  type ShownGarden = { garden: Garden; problem: BrowserGardenProblem | null };

  type Props = {
    gardens: ShownGarden[];
    isNew: boolean;
    isRetrying: boolean;
    onretry: () => void;
    ondelete: (garden: Garden, typedName: string) => Promise<DeleteResult>;
  };

  const TILTS = [-4, 3];

  let { gardens, isNew, isRetrying, onretry, ondelete }: Props = $props();

  let cards = $state<(HTMLButtonElement | null)[]>([]);
  let openGarden = $state.raw(untrack(() => (isNew ? gardens[0].garden : null)));
  let isSettling = $state(untrack(() => isNew));

  const openIndex = $derived(gardens.findIndex(({ garden }) => isOpen(garden)));
  const openCard = $derived(cards[openIndex]);

  function isOpen(garden: Garden): boolean {
    return openGarden !== null && isSameGarden(garden, openGarden);
  }

  async function close() {
    const closing = openCard;
    openGarden = null;
    isSettling = false;

    await tick();
    closing?.focus();
  }
</script>

<section inert={openIndex >= 0}>
  <GardensCard>
    {#snippet heading()}
      <h1>Your gardens</h1>
      {#if gardens.length === 1}
        <p>
          {isSavedToAccount(gardens[0].garden) ? "Saved to your account" : "Saved in this browser"}
        </p>
      {/if}
    {/snippet}
    <div class="packets">
      {#each gardens as { garden, problem }, i (i)}
        {#snippet note()}
          {#if problem !== null}
            <GardenNote {problem} {isRetrying} {onretry} />
          {/if}
        {/snippet}
        <SmallPacket
          {garden}
          tilt={TILTS[i]}
          isOpen={openIndex === i}
          bind:card={cards[i]}
          onopen={() => (openGarden = garden)}
          {note}
        />
      {/each}
    </div>
  </GardensCard>
</section>

{#if openIndex >= 0 && openCard}
  <OpenGarden
    garden={gardens[openIndex].garden}
    card={openCard}
    tilt={TILTS[openIndex]}
    isNew={isSettling}
    {ondelete}
    onclose={close}
  />
{/if}

<style>
  h1 {
    width: min-content;
  }

  p {
    width: fit-content;
    margin: var(--medium-space) 0 0;
    padding: 0.25rem 0.75rem;
    border: var(--chunky-outline) solid var(--ink);
    border-radius: var(--pill-radius);
    background: var(--surface);
    box-shadow: var(--small-chunky-shadow);
    font-size: var(--small-font-size);
    font-weight: var(--bold);
    rotate: -3deg;
  }

  .packets {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 3.5rem 6rem;
  }

  @media (max-width: 84rem) {
    h1 {
      width: auto;
    }
  }

  @media (max-width: 35rem) {
    p {
      margin-inline: auto;
    }
  }
</style>
