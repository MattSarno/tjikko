<script lang="ts">
  type Props = {
    drawing: string;
    color: string;
    years: number[];
    label: string;
    isPicked?: boolean;
    onclick: () => void;
  };

  let { drawing, color, years, label, isPicked, onclick }: Props = $props();
</script>

<button
  class:picked={isPicked}
  type="button"
  aria-label={label}
  aria-pressed={isPicked}
  {onclick}
>
  <span style:color aria-hidden="true">{@html drawing}</span>
  {#each years as year (year)}
    <div>{year}</div>
  {/each}
</button>

<style>
  button {
    flex: none;
    display: flex;
    flex-direction: column;
    align-items: center;
    width: 3.375rem;
    padding: 0;
    border: 0;
    border-radius: var(--control-radius);
    background: none;
    color: var(--muted-text);
    font: inherit;
    font-size: var(--small-font-size);
    line-height: 1.2;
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
    display: grid;
    align-content: end;
    width: 2.875rem;
    height: 4.25rem;
  }

  .picked span {
    width: 3.375rem;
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
