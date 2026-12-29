<script lang="ts">
  import Info from "@lucide/svelte/icons/info";
  import RotateCw from "@lucide/svelte/icons/rotate-cw";
  import { Tooltip } from "../design-system";
  import type { BrowserGardenProblem } from "./browser-garden-problem";

  type Props = { problem: BrowserGardenProblem; isRetrying: boolean; onretry: () => void };

  let { problem, isRetrying, onretry }: Props = $props();
</script>

<div class={problem}>
  {#if problem === "account-full"}
    <span>Saved in your browser</span>
    <Tooltip text="Accounts currently only support one garden." opensOnTap>
      {#snippet children(tooltipId)}
        <button class="info" type="button" aria-label="Why?" aria-describedby={tooltipId}>
          <Info />
        </button>
      {/snippet}
    </Tooltip>
  {:else}
    <span role="status">{isRetrying ? "Saving…" : "Not saved to account"}</span>
    <Tooltip text="Try again">
      <button
        class="retry"
        class:retrying={isRetrying}
        type="button"
        aria-label="Try again"
        aria-disabled={isRetrying}
        onclick={onretry}
      >
        <RotateCw />
      </button>
    </Tooltip>
  {/if}
</div>

<style>
  div {
    display: flex;
    align-items: center;
    border: var(--chunky-outline) solid var(--ink);
    border-radius: var(--pill-radius);
    background: var(--sun);
    box-shadow: var(--small-chunky-shadow);
    color: var(--ink);
    font-size: var(--tiny-font-size);
    font-weight: var(--bold);
    line-height: 1.25;
    white-space: nowrap;
  }

  .account-full {
    gap: 0.125rem;
    padding: 0.0625rem 0.1875rem 0.0625rem 0.75rem;
  }

  .not-saved {
    gap: var(--small-space);
    padding: 0.1875rem var(--small-space) 0.1875rem 0.75rem;
  }

  button {
    box-sizing: border-box;
    display: grid;
    place-items: center;
    width: 1.5rem;
    height: 1.5rem;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: none;
    color: inherit;
  }

  button:focus-visible {
    outline-color: var(--ink);
    outline-offset: 0;
  }

  button :global(svg) {
    width: var(--icon-size);
    height: var(--icon-size);
  }

  .info {
    cursor: default;
  }

  .retry {
    border: var(--chunky-outline) solid var(--ink);
    background: var(--sky);
    cursor: pointer;
  }

  .retry :global(svg) {
    width: 0.75rem;
    height: 0.75rem;
    stroke-width: 2.5;
  }

  .retry:hover {
    background: var(--sky-hover);
  }

  .retry:active {
    scale: 0.9;
  }

  .retrying {
    cursor: default;
  }

  @media (prefers-reduced-motion: no-preference) {
    .retrying :global(svg) {
      animation: spin 800ms linear infinite;
    }
  }

  @keyframes spin {
    to {
      rotate: 360deg;
    }
  }
</style>
