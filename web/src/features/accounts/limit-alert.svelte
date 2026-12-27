<script lang="ts">
  import type { Snippet } from "svelte";
  import { Alert } from "../design-system";
  import Countdown from "./countdown.svelte";

  type Props = { retryAt: number | null; onfinished: () => void; children: Snippet };

  let { retryAt, onfinished, children }: Props = $props();
</script>

<Alert variant="error">
  {@render children()}
  {#if retryAt === null}
    Please wait a moment and try again.
  {:else}
    Try again in <Countdown until={retryAt} {onfinished} />
  {/if}
</Alert>
