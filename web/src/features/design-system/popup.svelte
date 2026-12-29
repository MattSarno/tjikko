<script lang="ts">
  import { onMount, type Snippet } from "svelte";

  type Props = {
    title: string;
    canClose?: boolean;
    onclose: () => void;
    children: Snippet<[() => void]>;
  };

  let { title, canClose = true, onclose, children }: Props = $props();

  const titleId = $props.id();

  let dialog: HTMLDialogElement;

  onMount(() => dialog.showModal());

  function cancel(event: Event) {
    if (!canClose) event.preventDefault();
  }
</script>

<dialog bind:this={dialog} aria-labelledby={titleId} oncancel={cancel} {onclose}>
  <h2 id={titleId}>{title}</h2>
  {@render children(() => dialog.close())}
</dialog>

<style>
  dialog {
    box-sizing: border-box;
    width: min(26rem, 100% - 2 * var(--medium-space));
    margin: auto;
    padding: var(--large-space);
    border: var(--chunky-outline) solid var(--ink);
    border-radius: var(--card-radius);
    background: var(--surface);
    box-shadow: var(--big-chunky-shadow);
    color: var(--text);
  }

  dialog::backdrop {
    background: var(--backdrop);
  }

  h2 {
    margin: 0 0 var(--medium-space);
    font-size: var(--large-font-size);
  }

  @media (prefers-reduced-motion: no-preference) {
    dialog {
      animation: pop 250ms cubic-bezier(0.34, 1.56, 0.64, 1);
    }
  }

  @keyframes pop {
    from {
      opacity: 0;
      transform: scale(0.85);
    }
  }
</style>
