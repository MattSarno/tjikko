<script lang="ts">
  import { MONTHS, daysInMonth } from "./calendar";

  type Fill = { from: number; to: number };

  let { start, end }: { start: string | null; end: string | null } = $props();

  const seasonFills = $derived.by((): Fill[] => {
    if (start === null || end === null) return [];

    const from = monthsIntoYear(start, "start of day");
    const to = monthsIntoYear(end, "end of day");
    const crossesNewYear = start > end;

    if (crossesNewYear) {
      return [
        { from: 0, to },
        { from, to: MONTHS.length },
      ];
    }
    return [{ from, to }];
  });

  function monthsIntoYear(date: string, moment: "start of day" | "end of day"): number {
    const [month, day] = date.split("-").map(Number);
    const daysPassed = moment === "start of day" ? day - 1 : day;

    return month - 1 + daysPassed / daysInMonth(month);
  }

  function fillsWithin(month: number): Fill[] {
    const fills: Fill[] = [];

    for (const season of seasonFills) {
      const from = Math.max(season.from - month, 0);
      const to = Math.min(season.to - month, 1);

      if (from < to) fills.push({ from, to });
    }

    return fills;
  }
</script>

<div class="months" aria-hidden="true">
  {#each MONTHS as name, month (name)}
    <div>
      <div class="square">
        {#each fillsWithin(month) as { from, to } (from)}
          <div class="fill" style:left="{from * 100}%" style:width="{(to - from) * 100}%"></div>
        {/each}
      </div>
      {name[0]}
    </div>
  {/each}
</div>

<style>
  .months {
    display: grid;
    grid-template-columns: repeat(12, minmax(0, 1fr));
    gap: 2px;
    color: var(--muted-text);
    font-size: var(--small-font-size);
    text-align: center;
  }

  .square {
    position: relative;
    height: var(--medium-space);
    border-radius: 3px;
    background: var(--line);
    overflow: hidden;
  }

  .fill {
    position: absolute;
    inset-block: 0;
    background: var(--accent);
  }
</style>
