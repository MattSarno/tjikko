<script module lang="ts">
  export const path = "/";
</script>

<script lang="ts">
  import { getVersion } from "./version";
</script>

<svelte:head>
  <title>Tjikko</title>
</svelte:head>

<h1>Tjikko</h1>
{#await getVersion() then version}
  {#if version.status === "available"}
    <p>v{version.number}</p>
  {:else}
    <p>backend unreachable</p>
  {/if}
{/await}
