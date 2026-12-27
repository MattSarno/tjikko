<script lang="ts" generics="Value">
  import type { HTMLSelectAttributes } from "svelte/elements";

  type Props = Omit<HTMLSelectAttributes, "value"> & {
    placeholder: string;
    value: Value | null;
  };

  let { placeholder, value = $bindable(), children, ...selectAttributes }: Props = $props();
</script>

<select {...selectAttributes} bind:value>
  <option value={null} disabled hidden>{placeholder}</option>
  {@render children?.()}
</select>

<style>
  select {
    box-sizing: border-box;
    width: 100%;
    padding: var(--small-space);
    border: var(--border-width) solid var(--muted-text);
    border-radius: var(--control-radius);
    background: var(--surface);
    color: var(--text);
    font: inherit;
  }

  select:disabled {
    opacity: var(--disabled-opacity);
  }
</style>
