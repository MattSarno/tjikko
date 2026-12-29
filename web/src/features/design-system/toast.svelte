<script lang="ts">
  import X from "@lucide/svelte/icons/x";
  import type { ToastKind } from "./shown-toasts.svelte";

  const TIME_SHOWN = 6000;

  type Props = { kind: ToastKind; message: string; isPaused: boolean; onclose: () => void };

  let { kind, message, isPaused, onclose }: Props = $props();

  $effect(() => {
    if (isPaused) return;

    const timer = setTimeout(() => onclose(), TIME_SHOWN);
    return () => clearTimeout(timer);
  });
</script>

<div class={kind}>
  <p>{message}</p>
  <button type="button" aria-label="Close" onclick={onclose}><X /></button>
</div>

<style>
  div {
    display: flex;
    align-items: start;
    gap: var(--small-space);
    padding: var(--small-space);
    border: var(--chunky-outline) solid var(--ink);
    border-radius: var(--card-radius);
    box-shadow: var(--chunky-shadow);
    color: var(--ink);
  }

  .success {
    background: var(--leaf);
  }

  .warning {
    background: var(--sun);
  }

  .error {
    background: var(--pink);
  }

  p {
    min-width: 0;
    margin: 0;
    padding: var(--small-space);
    font-weight: var(--bold);
    overflow-wrap: anywhere;
  }

  button {
    display: grid;
    padding: calc(var(--small-space) + (1.5rem - var(--icon-size)) / 2);
    border: 0;
    border-radius: var(--control-radius);
    background: none;
    color: inherit;
    cursor: pointer;
  }

  button:hover {
    background: color-mix(in srgb, currentColor 15%, transparent);
  }

  button:focus-visible {
    outline-color: currentColor;
  }

  button :global(svg) {
    width: var(--icon-size);
    height: var(--icon-size);
  }
</style>
