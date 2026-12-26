<script lang="ts">
  import { Alert, Button } from "../design-system";
  import { currentPath } from "../routing";
  import { currentSession } from "./current-session.svelte";
  import { path as signInPath } from "./sign-in-page.svelte";

  const isOnSignInPage = $derived(currentPath() === signInPath);
</script>

{#await currentSession() then session}
  {#if session.status === "signed-in"}
    <span title={session.email}>{session.email}</span>
  {:else if session.status === "signed-out"}
    {#if !isOnSignInPage}
      <Button variant="quiet" href={signInPath}>Sign in</Button>
    {/if}
  {:else}
    <Alert variant="error">Sign-in unavailable</Alert>
  {/if}
{/await}

<style>
  span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
