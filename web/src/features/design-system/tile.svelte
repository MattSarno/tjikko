<script lang="ts">
  type Props = { picture: string; color: string; pictureTilt?: number };

  let { picture, color, pictureTilt = 0 }: Props = $props();
</script>

<div style:background={color}>
  <img src={picture} alt="" style:rotate="{pictureTilt}deg" />
</div>

<style>
  div {
    padding: 11%;
    border: var(--chunky-outline) solid var(--ink);
    border-radius: 23%;
    box-shadow: var(--small-chunky-shadow);
  }

  img {
    display: block;
    width: 100%;
    aspect-ratio: 1;
    object-fit: contain;
  }
</style>
