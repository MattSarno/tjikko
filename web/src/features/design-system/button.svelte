<script lang="ts">
  import type { Snippet } from "svelte";

  type Link = { href: string };
  type Action = { type: "button" | "submit"; disabled?: boolean; onclick?: () => void };
  type Props = { variant?: "primary" | "quiet" | "danger"; children: Snippet } & (Link | Action);

  let { variant = "primary", children, ...rest }: Props = $props();
</script>

{#if "href" in rest}
  <a class={variant} {...rest}>{@render children()}</a>
{:else}
  <button class={variant} {...rest}>{@render children()}</button>
{/if}

<style>
  a,
  button {
    box-sizing: border-box;
    display: inline-block;
    padding: var(--small-space) var(--medium-space);
    border: var(--chunky-outline) solid var(--ink);
    border-radius: var(--control-radius);
    box-shadow: var(--small-chunky-shadow);
    font: inherit;
    font-weight: var(--bold);
    text-align: center;
    text-decoration: none;
    cursor: pointer;
  }

  a:focus-visible,
  button:focus-visible {
    outline: var(--chunky-focus);
    outline-offset: calc(-1 * var(--chunky-outline));
  }

  a:active,
  button:active:not(:disabled) {
    transform: var(--press-in);
    box-shadow: none;
  }

  .primary {
    background: var(--accent);
    color: var(--on-accent);
  }

  .primary:focus-visible {
    outline-color: var(--peach);
  }

  .primary:hover:not(:disabled) {
    background: var(--accent-hover);
  }

  .quiet {
    background: var(--surface);
    color: var(--text);
  }

  .quiet:hover:not(:disabled) {
    background: var(--hover-background);
  }

  .danger {
    background: var(--pink);
    color: var(--ink);
  }

  .danger:hover:not(:disabled) {
    background: var(--pink-hover);
  }

  button:disabled {
    opacity: var(--disabled-opacity);
    cursor: default;
  }
</style>
