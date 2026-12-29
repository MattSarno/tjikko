<script lang="ts">
  import { currentSession, mayHaveCurrentSession, refreshSession } from "../accounts";
  import { accountGardens, type AccountGardens } from "./account-gardens";
  import FirstVisit from "./first-visit.svelte";
  import { isInAccount, type Garden } from "./garden";
  import { gardenToShow } from "./garden-to-show";
  import LoadingGardens from "./loading-gardens.svelte";
  import { savedGarden } from "./saved-garden";
  import UnreachableGardens from "./unreachable-gardens.svelte";
  import YourGardens from "./your-gardens.svelte";

  let account = $state.raw<AccountGardens | { status: "loading" }>({ status: "loading" });
  let browser = $state.raw(savedGarden());
  let isNew = $state(false);

  const shown = $derived(
    gardenToShow(account, browser, { mayBeSignedIn: mayHaveCurrentSession() }),
  );

  $effect(() => {
    let isOutdated = false;
    account = { status: "loading" };

    void currentSession()
      .then((session) => (session.status === "signed-in" ? accountGardens() : session))
      .then((loaded) => {
        if (!isOutdated) account = loaded;
      });

    return () => {
      isOutdated = true;
    };
  });

  function showNewGarden(garden: Garden) {
    if (isInAccount(garden)) {
      account = { status: "loaded", gardens: [garden] };
    } else {
      browser = { status: "found", garden };
    }

    isNew = true;
  }
</script>

<svelte:window onstorage={() => (browser = savedGarden())} />

{#if shown.status === "found"}
  <YourGardens garden={shown.garden} {isNew} />
{:else if shown.status === "loading"}
  <LoadingGardens />
{:else if shown.status === "unavailable"}
  <UnreachableGardens onretry={refreshSession} />
{:else}
  <FirstVisit oncreated={showNewGarden} />
{/if}
