<script lang="ts">
  import { readableYears } from "./calendar";
  import { seasonStatus, seasonYears, type Season } from "./seasons";
  import seedPacket from "./seed-packet.svg?raw";

  type Props = { season: Season; today: string; isPicked: boolean; onpick: () => void };

  let { season, today, isPicked, onpick }: Props = $props();
</script>

<button class:picked={isPicked} type="button" aria-pressed={isPicked} onclick={onpick}>
  <span class={seasonStatus(season, today)} aria-hidden="true">{@html seedPacket}</span>
  {readableYears(seasonYears(season))}
</button>

<style>
  button {
    flex: none;
    display: flex;
    flex-direction: column;
    justify-content: flex-end;
    align-items: center;
    width: 3.625rem;
    height: 5.75rem;
    padding: 0;
    border: 0;
    border-radius: var(--control-radius);
    background: none;
    color: var(--muted-text);
    font: inherit;
    font-size: var(--small-font-size);
    white-space: nowrap;
    cursor: pointer;
  }

  button:focus-visible {
    outline: var(--chunky-focus);
    outline-offset: -3px;
  }

  button:hover,
  .picked {
    color: var(--text);
  }

  .picked {
    font-weight: var(--extra-bold);
  }

  span {
    width: 2.875rem;
  }

  .picked span {
    width: 3.375rem;
  }

  span :global(svg) {
    display: block;
  }

  .finished {
    color: var(--tan);
  }

  .growing-now {
    color: var(--leaf);
  }

  .coming-up {
    color: var(--sky);
  }

  @media (prefers-reduced-motion: no-preference) {
    button {
      transition: translate 150ms;
    }

    button:hover:not(.picked) {
      translate: 0 -0.25rem;
    }

    span {
      transition: width 200ms ease-out;
    }
  }
</style>
