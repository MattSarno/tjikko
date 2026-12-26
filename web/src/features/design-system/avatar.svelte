<script lang="ts">
  let { name }: { name: string } = $props();

  const initial = $derived(name.charAt(0).toUpperCase());
</script>

<span role="img" aria-label={name} title={name}>{initial}</span>

<style>
  span {
    display: grid;
    place-items: center;
    width: var(--avatar-size);
    height: var(--avatar-size);
    border-radius: 50%;
    background: var(--accent);
    color: var(--on-accent);
    font-weight: var(--bold);
  }

  :global(button) > span {
    cursor: pointer;
  }

  :global(button:hover) > span {
    background: var(--accent-hover);
  }
</style>
