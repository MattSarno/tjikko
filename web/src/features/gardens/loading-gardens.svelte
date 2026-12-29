<script lang="ts">
  import { onMount } from "svelte";
  import { Hint } from "../design-system";

  const A_SECOND = 1000;

  let isSlow = $state(false);

  onMount(() => {
    const timer = setTimeout(() => (isSlow = true), A_SECOND);

    return () => clearTimeout(timer);
  });
</script>

<div role="status">
  {#if isSlow}
    <Hint>Loading your garden…</Hint>
  {/if}
</div>

<style>
  div {
    text-align: center;
  }
</style>
