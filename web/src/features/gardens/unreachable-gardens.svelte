<script lang="ts">
  import { Button } from "../design-system";

  let { onretry }: { onretry: () => void } = $props();
</script>

<div class="page">
  <div role="alert">
    <h1>Something went wrong</h1>
    <p>We couldn't load your garden. Anything saved to your account is safe.</p>
  </div>
  <Button type="button" onclick={onretry}>Try again</Button>
</div>

<style>
  .page {
    display: grid;
    place-content: center;
    justify-items: center;
    gap: var(--large-space);
    min-height: calc(100dvh - var(--header-height) - 2 * var(--large-space));
    text-align: center;
  }

  h1,
  p {
    margin: 0;
  }
</style>
