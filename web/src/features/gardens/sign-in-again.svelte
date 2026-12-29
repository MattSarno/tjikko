<script lang="ts">
  import { onMount } from "svelte";
  import { signInPath } from "../accounts";
  import { Alert, Button } from "../design-system";
  import type { Garden } from "./garden";
  import GardenPacket from "./garden-packet.svelte";
  import { pressedEscape } from "./pressed-escape";

  let { garden, onnotnow }: { garden: Garden; onnotnow: () => void } = $props();

  let actions: HTMLElement;

  onMount(() => actions.querySelector("a")?.focus());

  function leaveWithEscape(event: KeyboardEvent) {
    if (pressedEscape(event)) onnotnow();
  }
</script>

<svelte:window onkeydown={leaveWithEscape} />

<GardenPacket {garden}>
  <Alert>You're signed out now. Sign in to save this garden to your account.</Alert>
  <div class="actions" bind:this={actions}>
    <Button type="button" variant="quiet" onclick={onnotnow}>Not now</Button>
    <Button href={signInPath}>Sign in</Button>
  </div>
</GardenPacket>

<style>
  .actions {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: var(--small-space);
    margin-top: auto;
  }
</style>
