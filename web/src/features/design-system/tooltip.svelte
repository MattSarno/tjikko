<script lang="ts">
  import type { Snippet } from "svelte";

  type Props = { text: string; opensOnTap?: boolean; children: Snippet<[string]> };

  let { text, opensOnTap = false, children }: Props = $props();

  const id = $props.id();

  let trigger: HTMLElement;
  let isOpen = $state(false);

  function hover(event: PointerEvent) {
    if (event.pointerType === "mouse") isOpen = event.type === "pointerenter";
  }

  function focus(event: FocusEvent) {
    const usedKeyboard = event.target instanceof Element && event.target.matches(":focus-visible");
    if (usedKeyboard) isOpen = true;
  }

  function tap() {
    if (opensOnTap) isOpen = true;
  }

  function closeFromOutside(event: PointerEvent) {
    if (event.target instanceof Node && !trigger.contains(event.target)) isOpen = false;
  }

  function closeWithEscape(event: KeyboardEvent) {
    if (event.key === "Escape") isOpen = false;
  }
</script>

<svelte:window onpointerdown={closeFromOutside} onkeydown={closeWithEscape} />

<span
  bind:this={trigger}
  class="trigger"
  role="presentation"
  onpointerenter={hover}
  onpointerleave={hover}
  onfocusin={focus}
  onfocusout={() => (isOpen = false)}
  onclick={tap}
>
  {@render children(id)}
  <span class="tooltip" class:open={isOpen} role="tooltip" {id}>{text}</span>
</span>

<style>
  .trigger {
    position: relative;
    display: grid;
  }

  .tooltip {
    position: absolute;
    right: 0;
    bottom: calc(100% + var(--small-space));
    box-sizing: border-box;
    width: max-content;
    max-width: 12rem;
    padding: 0.25rem var(--small-space);
    border: var(--chunky-outline) solid var(--ink);
    border-radius: var(--control-radius);
    background: var(--surface);
    box-shadow: var(--small-chunky-shadow);
    color: var(--text);
    font-weight: normal;
    text-align: left;
    white-space: normal;
    visibility: hidden;
    pointer-events: none;
  }

  .open {
    visibility: visible;
  }
</style>
