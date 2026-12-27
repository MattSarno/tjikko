<script lang="ts">
  import type { Component, Snippet } from "svelte";

  type Props = { icon: Component; disabled?: boolean; onclick: () => void; children: Snippet };

  let { icon: Icon, disabled = false, onclick, children }: Props = $props();
</script>

<button type="button" {disabled} {onclick}>
  <span><Icon /></span>
  {@render children()}
</button>

<style>
  button {
    display: flex;
    align-items: center;
    gap: var(--small-space);
    width: 100%;
    padding: var(--small-space);
    border: 0;
    border-radius: var(--control-radius);
    background: none;
    color: inherit;
    font: inherit;
    font-size: var(--small-font-size);
    text-align: left;
    cursor: pointer;
  }

  button:hover:not(:disabled) {
    background: var(--hover-background);
  }

  button:disabled {
    opacity: var(--disabled-opacity);
    cursor: default;
  }

  span {
    display: grid;
    color: var(--muted-text);
  }

  span :global(svg) {
    width: var(--icon-size);
    height: var(--icon-size);
  }
</style>
