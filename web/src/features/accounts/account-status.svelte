<script lang="ts">
  import { Button } from "../design-system";
  import { currentPath } from "../routing";
  import AccountMenu from "./account-menu.svelte";
  import { currentSession, mayHaveCurrentSession, refreshSession } from "./current-session.svelte";
  import { changedInAnotherTab } from "./may-be-signed-in";
  import { path as signInPath } from "./sign-in-page.svelte";

  const isOnSignInPage = $derived(currentPath() === signInPath);

  function followOtherTabs(event: StorageEvent) {
    if (changedInAnotherTab(event)) refreshSession();
  }
</script>

<svelte:window onstorage={followOtherTabs} />

{#await currentSession() then session}
  {#if session.status === "signed-in"}
    <AccountMenu email={session.email} />
  {:else if !isOnSignInPage && (session.status === "signed-out" || !mayHaveCurrentSession())}
    <Button variant="quiet" href={signInPath}>Sign in</Button>
  {/if}
{/await}
