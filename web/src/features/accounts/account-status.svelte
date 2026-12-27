<script lang="ts">
  import { Alert, Button } from "../design-system";
  import { currentPath } from "../routing";
  import AccountMenu from "./account-menu.svelte";
  import { currentSession } from "./current-session.svelte";
  import { path as signInPath } from "./sign-in-page.svelte";

  const isOnSignInPage = $derived(currentPath() === signInPath);
</script>

{#await currentSession() then session}
  {#if session.status === "signed-in"}
    <AccountMenu email={session.email} />
  {:else if session.status === "signed-out"}
    {#if !isOnSignInPage}
      <Button variant="quiet" href={signInPath}>Sign in</Button>
    {/if}
  {:else}
    <Alert variant="error">Sign-in unavailable</Alert>
  {/if}
{/await}
