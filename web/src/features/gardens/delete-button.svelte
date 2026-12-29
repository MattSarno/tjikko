<script lang="ts">
  import Trash from "@lucide/svelte/icons/trash-2";
  import { Tooltip } from "../design-system";

  let { onclick }: { onclick: () => void } = $props();
</script>

<Tooltip text="Delete garden">
  <button type="button" aria-label="Delete garden" {onclick}>
    <Trash size="1.125rem" aria-hidden="true" />
  </button>
</Tooltip>

<style>
  button {
    display: grid;
    place-items: center;
    width: 2.25rem;
    height: 2.25rem;
    padding: 0;
    border: var(--chunky-outline) solid var(--ink);
    border-radius: var(--control-radius);
    background: var(--surface);
    box-shadow: var(--small-chunky-shadow);
    color: var(--text);
    cursor: pointer;
    rotate: 6deg;
  }

  button:hover {
    background: var(--pink);
    color: var(--ink);
  }

  button:focus-visible {
    outline: var(--chunky-focus);
    outline-offset: calc(-1 * var(--chunky-outline));
  }

  button:active {
    transform: var(--press-in);
    box-shadow: none;
  }
</style>
