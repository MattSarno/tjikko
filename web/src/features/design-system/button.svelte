<script lang="ts">
  import type { Snippet } from "svelte";

  type Link = { href: string };
  type Action = { type: "button" | "submit"; disabled?: boolean; onclick?: () => void };
  type Props = { variant?: "primary" | "quiet"; children: Snippet } & (Link | Action);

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
    padding: var(--small-space) var(--medium-space);
    border: var(--border-width) solid transparent;
    border-radius: var(--control-radius);
    font: inherit;
    font-weight: var(--bold);
    text-align: center;
    text-decoration: none;
    cursor: pointer;
  }

  .primary {
    background: var(--accent);
    color: var(--on-accent);
  }

  .primary:hover:not(:disabled) {
    background: var(--accent-hover);
  }

  .quiet {
    border-color: var(--line);
    background: var(--surface);
    color: var(--text);
  }

  .quiet:hover:not(:disabled) {
    border-color: var(--muted-text);
  }

  button:disabled {
    opacity: var(--disabled-opacity);
    cursor: default;
  }
</style>
