<script lang="ts" generics="Value">
  import ChevronDown from "@lucide/svelte/icons/chevron-down";
  import type { HTMLSelectAttributes } from "svelte/elements";

  type Props = Omit<HTMLSelectAttributes, "value"> & {
    placeholder: string;
    value: Value | null;
  };

  let { placeholder, value = $bindable(), children, ...selectAttributes }: Props = $props();
</script>

<div>
  <select {...selectAttributes} bind:value>
    <option value={null} disabled hidden>{placeholder}</option>
    {@render children?.()}
  </select>
  <ChevronDown size="1.25em" strokeWidth={3} aria-hidden="true" />
</div>

<style>
  div {
    position: relative;
    display: grid;
    align-items: center;
  }

  div > :global(svg) {
    position: absolute;
    right: var(--small-space);
    pointer-events: none;
  }

  select {
    appearance: none;
    padding-right: var(--large-space);
    cursor: pointer;
  }

  select:hover:not(:disabled) {
    background: var(--hover-background);
  }

  select:disabled {
    opacity: var(--disabled-opacity);
    cursor: default;
  }
</style>
