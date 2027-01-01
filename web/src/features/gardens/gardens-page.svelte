<script lang="ts">
  import {
    currentSession,
    mayHaveCurrentSession,
    refreshSession,
    takeJustSignedIn,
  } from "../accounts";
  import { showToast } from "../design-system";
  import { accountGardens, type AccountGardens } from "./account-gardens";
  import { browserGardenProblem } from "./browser-garden-problem";
  import { deleteAndTakeOver, type TakeOverResult } from "./delete-and-take-over";
  import FirstVisit from "./first-visit.svelte";
  import { isSameGarden, isSavedToAccount, type Garden } from "./garden";
  import { gardenToShow } from "./garden-to-show";
  import LoadingGardens from "./loading-gardens.svelte";
  import { moveToAccount } from "./move-to-account";
  import { savedGarden } from "./saved-garden";
  import UnreachableGardens from "./unreachable-gardens.svelte";
  import YourGardens from "./your-gardens.svelte";

  const TAKEOVER_PAUSE = 750;

  let account = $state.raw<AccountGardens | { status: "loading" }>({ status: "loading" });
  let browser = $state.raw(savedGarden());
  let isNew = $state(false);
  let isRetrying = $state(false);
  let saving: Promise<unknown> | undefined;

  const shown = $derived(
    gardenToShow(account, browser, { mayBeSignedIn: mayHaveCurrentSession() }),
  );
  const problem = $derived(
    browserGardenProblem(account, browser, { mayBeSignedIn: mayHaveCurrentSession() }),
  );

  $effect(() => {
    let isOutdated = false;
    account = { status: "loading" };

    void currentSession()
      .then((session) => (session.status === "signed-in" ? signedInGardens() : session))
      .then((loaded) => {
        if (isOutdated) return;

        account = loaded;
        browser = savedGarden();
      });

    return () => {
      isOutdated = true;
    };
  });

  function signedInGardens(): Promise<AccountGardens> {
    return takeJustSignedIn() ? saveBrowserGarden() : accountGardens();
  }

  function saveBrowserGarden(): Promise<AccountGardens> {
    const moving = moveBrowserGarden();
    saving = moving;

    return moving;
  }

  async function moveBrowserGarden(): Promise<AccountGardens> {
    const move = await moveToAccount();
    if (move.status !== "moved") return accountGardens();

    showSavedToast(move.garden);
    return { status: "loaded", gardens: [move.garden] };
  }

  async function retry() {
    if (isRetrying) return;
    isRetrying = true;

    account = await saveBrowserGarden();
    browser = savedGarden();
    isRetrying = false;

    if (account.status === "signed-out") refreshSession();
  }

  async function deleteShown(garden: Garden, typedName: string): Promise<TakeOverResult> {
    await saving;

    const deleting = deleteAndTakeOver(garden, typedName, {
      mayBeSignedIn: mayHaveCurrentSession(),
      ondeleted: () => showDeleted(garden),
    });
    saving = deleting;

    const result = await deleting;
    if (result.status === "deleted") showTakeOver(result.takenOverBy);

    return result;
  }

  async function showDeleted(deleted: Garden) {
    showWithout(deleted);
    showToast("success", `${deleted.name} was deleted.`);

    if (browser.status === "none" || !mayHaveCurrentSession()) return;
    isRetrying = true;
    await new Promise((resolve) => setTimeout(resolve, TAKEOVER_PAUSE));
  }

  function showTakeOver(garden: Garden | null) {
    isRetrying = false;
    if (!garden) return;

    account = { status: "loaded", gardens: [garden] };
    browser = savedGarden();
    showSavedToast(garden);
  }

  function showWithout(deleted: Garden) {
    browser = savedGarden();

    if (account.status === "loaded") {
      const gardens = account.gardens.filter((garden) => !isSameGarden(garden, deleted));
      account = { status: "loaded", gardens };
    } else {
      refreshSession();
    }
  }

  function showSavedToast(garden: Garden) {
    showToast("success", `${garden.name} is now saved to your account.`);
  }

  function shownGardens(garden: Garden) {
    if (problem !== "account-full" || browser.status === "none") return [{ garden, problem }];

    return [
      { garden, problem: null },
      { garden: browser.garden, problem },
    ];
  }

  function showNewGarden(garden: Garden) {
    if (isSavedToAccount(garden)) {
      account = { status: "loaded", gardens: [garden] };
    } else {
      browser = { status: "found", garden };
    }

    isNew = true;
  }
</script>

<svelte:window onstorage={() => (browser = savedGarden())} />

{#if shown.status === "found"}
  <YourGardens gardens={shownGardens(shown.garden)} {isNew} {isRetrying} onretry={retry} ondelete={deleteShown} />
{:else if shown.status === "loading"}
  <LoadingGardens />
{:else if shown.status === "unavailable"}
  <UnreachableGardens onretry={refreshSession} />
{:else}
  <FirstVisit oncreated={showNewGarden} />
{/if}
