<script lang="ts">
  import { Select } from "../design-system";
  import { MONTHS, daysInMonth, monthDay } from "./calendar";
  import { pickableDays } from "./pickable-days";

  type Props = { label: string; otherDate: string | null; value: string | null };

  let { label, otherDate, value = $bindable() }: Props = $props();

  let month = $state<number | null>(null);
  let day = $state<number | null>(null);

  const dayCount = $derived(month === null ? 0 : daysInMonth(month));
  const pickable = $derived(month === null ? [] : pickableDays(month, otherDate));

  function pickMonth(picked: number | null) {
    month = picked;
    if (day !== null && !pickable.includes(day)) day = null;
    updateValue();
  }

  function pickDay(picked: number | null) {
    day = picked;
    updateValue();
  }

  function updateValue() {
    value = month === null || day === null ? null : monthDay(month, day);
  }
</script>

<div>
  <span>{label}</span>
  <Select
    aria-label="{label} month"
    placeholder="Month"
    required
    bind:value={() => month, pickMonth}
  >
    {#each MONTHS as name, index (name)}
      <option value={index + 1}>{name}</option>
    {/each}
  </Select>
  <Select
    aria-label="{label} day"
    placeholder="Day"
    required
    disabled={month === null}
    bind:value={() => day, pickDay}
  >
    {#each { length: dayCount }, index}
      {@const number = index + 1}
      <option value={number} disabled={!pickable.includes(number)}>{number}</option>
    {/each}
  </Select>
</div>

<style>
  div {
    display: grid;
    grid-template-columns: 3rem minmax(0, 1fr) 5rem;
    gap: var(--small-space);
    align-items: center;
  }

  span {
    font-weight: var(--bold);
  }
</style>
