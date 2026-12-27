<script lang="ts">
  import { Button } from "../design-system";
  import { homePath } from "./paths.svelte";
</script>

<svelte:head>
  <title>Page not found - Tjikko</title>
</svelte:head>

<h1>Page not found</h1>
<p>There is nothing at this address.</p>
<Button href={homePath}>Go to the homepage</Button>
