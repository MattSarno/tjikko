<script lang="ts">
  import { Button, Card } from "../design-system";
  import picture from "./tomato-planter.svg";

  let { oncreate }: { oncreate: () => void } = $props();
</script>

<section>
  <img src={picture} alt="" />
  <Card>
    <h1>Every garden starts somewhere</h1>
    <p>Give yours a name and a growing season.</p>
    <Button type="button" onclick={oncreate}>Create a garden</Button>
  </Card>
</section>

<style>
  section {
    position: relative;
    isolation: isolate;
    display: grid;
    place-content: center;
    min-height: calc(100dvh - var(--header-height));
    box-sizing: border-box;
    margin: calc(-1 * var(--large-space));
    padding: var(--large-space);
  }

  img {
    position: absolute;
    inset: 0;
    z-index: -1;
    width: 100%;
    height: 100%;
  }

  h1,
  p {
    margin: 0;
  }

  h1 {
    font-size: var(--large-font-size);
  }
</style>
