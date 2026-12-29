<script lang="ts">
  import { signInPath } from "../accounts";
  import { Alert, Button, Field, Popup } from "../design-system";
  import type { DeleteResult } from "./delete-garden";
  import type { Garden } from "./garden";

  type Props = {
    garden: Garden;
    ondelete: (typedName: string) => Promise<DeleteResult>;
    onclose: () => void;
  };

  let { garden, ondelete, onclose }: Props = $props();

  let field: Field;
  let typedName = $state("");
  let progress = $state<DeleteResult["status"] | "ready" | "deleting">("ready");

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (progress === "deleting") return;

    progress = "deleting";
    progress = (await ondelete(typedName)).status;

    if (progress === "wrong-name") {
      field.select();
      field.jiggle();
    }
  }
</script>

<Popup title="Delete this garden?" canClose={progress !== "deleting"} {onclose}>
  {#snippet children(close)}
    <form onsubmit={submit}>
      <p>
        This erases <strong>{garden.name}</strong> and everything in it for good. You can't get it back.
      </p>
      <Field
        bind:this={field}
        label="Type the garden's name to delete it"
        autocomplete="off"
        error={progress === "wrong-name" ? "That doesn't match the garden's name." : undefined}
        oninput={() => (progress = "ready")}
        readonly={progress === "deleting"}
        bind:value={typedName}
      />
      {#if progress === "unavailable"}
        <Alert>We couldn't delete your garden. Check your connection and try again.</Alert>
      {:else if progress === "signed-out"}
        <Alert>You're signed out now. Sign in to delete this garden.</Alert>
      {/if}
      <div class="actions">
        <Button type="button" variant="quiet" disabled={progress === "deleting"} onclick={close}>
          Cancel
        </Button>
        {#if progress === "signed-out"}
          <Button href={signInPath}>Sign in</Button>
        {:else}
          <Button type="submit" variant="danger" disabled={progress === "deleting"}>
            {progress === "deleting" ? "Deleting…" : "Delete"}
          </Button>
        {/if}
      </div>
    </form>
  {/snippet}
</Popup>

<style>
  form {
    display: grid;
    gap: var(--medium-space);
  }

  p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .actions {
    display: flex;
    justify-content: space-between;
    gap: var(--medium-space);
  }
</style>
