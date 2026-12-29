<script lang="ts">
  import { Button, Card } from "../design-system";
  import PottingBench from "./potting-bench.svelte";

  let { onretry }: { onretry: () => void } = $props();
</script>

<PottingBench>
  <Card>
    <div role="alert">
      <h1>We can't reach your garden right now</h1>
      <p>Anything saved to your account is safe.</p>
    </div>
    <Button type="button" onclick={onretry}>Try again</Button>
  </Card>
</PottingBench>

<style>
  div {
    display: grid;
    gap: var(--small-space);
  }

  h1,
  p {
    margin: 0;
  }

  h1 {
    font-size: var(--large-font-size);
  }
</style>
