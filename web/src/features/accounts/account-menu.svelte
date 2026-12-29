<script lang="ts">
  import LogOut from "@lucide/svelte/icons/log-out";
  import { Alert, Avatar, MenuItem } from "../design-system";
  import { refreshSession } from "./current-session.svelte";
  import { signOut } from "./sign-out";

  let { email }: { email: string } = $props();

  const menuId = $props.id();

  let progress = $state<"ready" | "signing-out" | "failed">("ready");

  async function leave() {
    progress = "signing-out";

    const result = await signOut();

    if (result.status === "signed-out") {
      refreshSession();
    } else {
      progress = "failed";
    }
  }
</script>

<button class="opener" type="button" popovertarget={menuId} aria-label="Your account">
  <Avatar name={email} />
</button>
<div class="menu" id={menuId} popover>
  <div class="account">
    <Avatar name={email} />
    <strong>{email}</strong>
  </div>
  <hr />
  {#if progress === "failed"}
    <div class="problem">
      <Alert>We couldn't sign you out. Please try again.</Alert>
    </div>
  {/if}
  <MenuItem icon={LogOut} disabled={progress === "signing-out"} onclick={leave}>
    {progress === "signing-out" ? "Signing out…" : "Sign out"}
  </MenuItem>
</div>

<style>
  .opener {
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: none;
    font: inherit;
  }

  .opener:focus-visible {
    outline: var(--chunky-focus);
    outline-color: var(--peach);
    outline-offset: calc(-1 * var(--chunky-outline));
  }

  .menu {
    box-sizing: border-box;
    position: fixed;
    inset: var(--header-height) var(--large-space) auto auto;
    width: 18rem;
    max-width: calc(100% - 2 * var(--large-space));
    margin: var(--small-space) 0 0;
    padding: var(--small-space);
    border: var(--chunky-outline) solid var(--ink);
    border-radius: var(--card-radius);
    background: var(--surface);
    box-shadow: var(--chunky-shadow);
    color: inherit;
  }

  .account {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: center;
    gap: var(--small-space);
    padding: var(--small-space);
    overflow-wrap: anywhere;
  }

  .problem {
    padding: var(--small-space);
  }

  strong {
    font-size: var(--small-font-size);
    font-weight: var(--bold);
  }

  hr {
    margin: var(--small-space);
    border: 0;
    border-top: var(--border-width) solid var(--line);
  }
</style>
