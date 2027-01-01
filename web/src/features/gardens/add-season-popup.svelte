<script lang="ts">
  import { Alert, Button, Popup } from "../design-system";
  import type { AddSeasonResult } from "./add-season";
  import { readableDate, readableYears } from "./calendar";
  import { seasonYears, type Season } from "./seasons";

  type Props = {
    season: Season;
    onadd: () => Promise<AddSeasonResult["status"]>;
    onclose: () => void;
  };

  let { season, onadd, onclose }: Props = $props();

  let progress = $state<AddSeasonResult["status"] | "ready" | "adding">("ready");

  const years = $derived(readableYears(seasonYears(season)));

  async function add(close: () => void) {
    progress = "adding";
    progress = await onadd();

    if (progress === "added") close();
  }
</script>

<Popup title="Add your {years} season?" canClose={progress !== "adding"} {onclose}>
  {#snippet children(close)}
    <div class="content">
      <p>It runs from {readableDate(season.startsOn)} to {readableDate(season.endsOn)}.</p>
      {#if progress === "unavailable"}
        <Alert>We couldn't add your season. Check your connection and try again.</Alert>
      {:else if progress === "not-saved"}
        <Alert>
          Your browser is blocking Tjikko from saving your season. Allow it, then try again.
        </Alert>
      {/if}
      <div class="actions">
        <Button type="button" variant="quiet" disabled={progress === "adding"} onclick={close}>
          Cancel
        </Button>
        <Button type="button" disabled={progress === "adding"} onclick={() => add(close)}>
          {progress === "adding" ? "Adding…" : `Add ${years}`}
        </Button>
      </div>
    </div>
  {/snippet}
</Popup>

<style>
  .content {
    display: grid;
    gap: var(--medium-space);
  }

  p {
    margin: 0;
  }

  .actions {
    display: flex;
    justify-content: space-between;
    gap: var(--medium-space);
  }
</style>
