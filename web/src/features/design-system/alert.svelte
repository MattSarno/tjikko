<script lang="ts">
  import type { Snippet } from "svelte";

  let { variant, children }: { variant: "notice" | "error"; children: Snippet } = $props();
</script>

<div class={variant} role={variant === "error" ? "alert" : "status"}>{@render children()}</div>

<style>
  div {
    padding: var(--small-space) var(--medium-space);
    border-radius: var(--control-radius);
  }

  .notice {
    background: var(--notice-background);
    color: var(--text);
  }

  .error {
    background: var(--error-background);
    color: var(--error);
  }
</style>
