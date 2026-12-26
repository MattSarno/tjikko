<script lang="ts">
  import { Alert, Button } from "../design-system";
  import { getSession } from "./session";
</script>

{#await getSession() then session}
  {#if session.status === "signed-in"}
    <span title={session.email}>{session.email}</span>
  {:else if session.status === "signed-out"}
    <Button variant="quiet" href="/sign-in">Sign in</Button>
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
