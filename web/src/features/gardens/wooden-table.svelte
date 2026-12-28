<script lang="ts">
  import { wobblyBox, wobblyLine } from "./wobbly-lines";

  const BOARD_HEIGHT = 116;
  const SHADOW_STEPS = [5, 4, 3, 2, 1];

  let width = $state(0);
  let height = $state(0);

  const outline = $derived(wobblyBox(width, height));
  const gaps = $derived.by(() => {
    const lines: string[] = [];

    for (let y = BOARD_HEIGHT; y < height; y += BOARD_HEIGHT) {
      lines.push(wobblyLine(y, width));
    }

    return lines;
  });
</script>

<div bind:clientWidth={width} bind:clientHeight={height} aria-hidden="true">
  {#if width > 0}
    <svg>
      <clipPath id="tabletop"><path d={outline} /></clipPath>

      {#each SHADOW_STEPS as step (step)}
        <path class="shadow" d={outline} transform="translate({step} {step})" />
      {/each}

      <path class="wood" d={outline} />
      <g clip-path="url(#tabletop)">
        {#each gaps as gap (gap)}
          <path class="gap" d={gap} />
        {/each}
      </g>
      <path class="outline" d={outline} />
    </svg>
  {/if}
</div>

<style>
  div,
  svg {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }

  svg {
    overflow: visible;
  }

  .shadow {
    fill: var(--ink);
  }

  .shadow,
  .outline {
    stroke: var(--ink);
    stroke-width: var(--chunky-outline);
  }

  .wood {
    fill: var(--wood);
  }

  .gap,
  .outline {
    fill: none;
  }

  .gap {
    stroke: var(--wood-gap);
    stroke-width: 4px;
  }
</style>
