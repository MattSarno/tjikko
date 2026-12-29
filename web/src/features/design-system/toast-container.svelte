<script lang="ts">
  import { flip } from "svelte/animate";
  import { backOut } from "svelte/easing";
  import { prefersReducedMotion } from "svelte/motion";
  import { scale } from "svelte/transition";
  import { closeToast, shownToasts, type ShownToast } from "./shown-toasts.svelte";
  import Toast from "./toast.svelte";

  let isHovered = $state(false);
  let isFocused = $state(false);

  const bounce = $derived({ start: 0.3, duration: motionTime(400), easing: backOut });
  const slide = $derived({ duration: motionTime(250) });

  function motionTime(milliseconds: number): number {
    return prefersReducedMotion.current ? 0 : milliseconds;
  }

  function close(toast: ShownToast) {
    isFocused = false;
    closeToast(toast);
  }
</script>

<div
  class="container"
  role="status"
  aria-atomic="false"
  onpointerenter={() => (isHovered = true)}
  onpointerleave={() => (isHovered = false)}
  onfocusin={() => (isFocused = true)}
  onfocusout={() => (isFocused = false)}
>
  {#each shownToasts() as toast (toast)}
    <div class="toast" transition:scale={bounce} animate:flip={slide}>
      <Toast
        kind={toast.kind}
        message={toast.message}
        isPaused={isHovered || isFocused}
        onclose={() => close(toast)}
      />
    </div>
  {/each}
</div>

<style>
  .container {
    position: fixed;
    top: calc(var(--header-height) + var(--medium-space));
    right: var(--large-space);
    z-index: 3;
    display: grid;
    justify-items: end;
    gap: var(--medium-space);
    max-width: min(24rem, 100% - 2 * var(--large-space));
  }

  .toast {
    transform-origin: top right;
  }
</style>
