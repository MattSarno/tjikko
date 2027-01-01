<script lang="ts">
  import { monthDayOf, readableDate, readableYears } from "./calendar";
  import MonthSquares from "./month-squares.svelte";
  import {
    isOnCalendar,
    seasonStatus,
    seasonYears,
    type Season,
    type SeasonStatus,
  } from "./seasons";

  const STATUS_NAMES: Record<SeasonStatus, string> = {
    "finished": "Finished",
    "growing-now": "Growing now",
    "coming-up": "Coming up",
  };

  let { season, today }: { season: Season; today: string } = $props();

  const status = $derived(seasonStatus(season, today));
</script>

<h3>
  {readableYears(seasonYears(season))}
  <span class={status}>{STATUS_NAMES[status]}</span>
</h3>
<div class="months">
  <MonthSquares
    start={monthDayOf(season.startsOn)}
    end={monthDayOf(season.endsOn)}
    today={isOnCalendar(today, season) ? monthDayOf(today) : null}
  />
</div>
<p>{readableDate(season.startsOn)} to {readableDate(season.endsOn)}</p>

<style>
  h3,
  p {
    margin: 0;
  }

  h3 {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.25rem 0.75rem;
    font-size: 2.5rem;
    font-weight: var(--extra-bold);
    line-height: 1;
  }

  span {
    padding: 0 0.625rem;
    border: var(--chunky-outline) solid var(--ink);
    border-radius: var(--pill-radius);
    color: var(--ink);
    font-size: var(--small-font-size);
    font-weight: var(--bold);
    line-height: 1.5;
    white-space: nowrap;
  }

  .finished {
    background: var(--tan);
  }

  .growing-now {
    background: var(--leaf);
  }

  .coming-up {
    background: var(--sky);
  }

  .months {
    padding-top: 1.25rem;
  }

  p {
    font-size: var(--small-font-size);
  }
</style>
