<script lang="ts">
  import { mayHaveCurrentSession } from "../accounts";
  import { Alert, Button, Field, Hint } from "../design-system";
  import { createGarden, type CreateGardenResult, type GardenProblem } from "./create-garden";
  import { isInAccount, type Garden } from "./garden";
  import MonthSquares from "./month-squares.svelte";
  import PacketBack from "./packet-back.svelte";
  import { pressedEscape } from "./pressed-escape";
  import SeasonDate from "./season-date.svelte";

  type Failure = Exclude<CreateGardenResult, { garden: Garden }>;
  type Progress = { status: "ready" } | { status: "saving" } | Failure;
  type Props = {
    oncreated: (garden: Garden) => void;
    onsignedout: (garden: Garden) => void;
    oncancel: () => void;
  };

  const LONGEST_NAME = 80;

  const PROBLEM_MESSAGES: Record<GardenProblem, string> = {
    "name-missing": "Give your garden a name.",
    "name-too-long": `Keep the name to ${LONGEST_NAME} characters.`,
    "name-has-control-characters": "The name has characters we can't use. Try typing it again.",
    "start-not-allowed": "Pick a different day for your season to start.",
    "end-not-allowed": "Pick a different day for your season to end.",
    "dates-are-the-same": "Your season can't start and end on the same day.",
    "today-not-allowed": "Your device's date looks wrong. Fix it and try again.",
  };

  let { oncreated, onsignedout, oncancel }: Props = $props();

  const seasonHintId = $props.id();

  let name = $state("");
  let start = $state<string | null>(null);
  let end = $state<string | null>(null);
  let progress = $state<Progress>({ status: "ready" });

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (start === null || end === null) return;

    progress = { status: "saving" };
    const result = await createGarden({ name, growingSeason: { start, end } }, new Date());

    if (!("garden" in result)) {
      progress = result;
      return;
    }

    const signInEnded = mayHaveCurrentSession() && !isInAccount(result.garden);
    if (result.status === "created" && signInEnded) {
      onsignedout(result.garden);
    } else {
      oncreated(result.garden);
    }
  }

  function cancelWithEscape(event: KeyboardEvent) {
    if (pressedEscape(event) && progress.status !== "saving") oncancel();
  }

  function failureMessage(failure: Failure): string {
    switch (failure.status) {
      case "refused":
        return PROBLEM_MESSAGES[failure.problem];
      case "limited":
        return "That's a lot of tries. Wait a minute, then try again.";
      case "account-full":
        return "Accounts currently only support one garden.";
      case "not-saved":
        return "Your browser is blocking Tjikko from saving your garden. Allow it, then try again.";
      case "unavailable":
        return "We couldn't save your garden. Check your connection and try again.";
    }
  }
</script>

<svelte:window onkeydown={cancelWithEscape} />

<PacketBack>
  <form onsubmit={submit}>
    <Field
      label="Garden name"
      placeholder="New garden"
      autocomplete="off"
      maxlength={LONGEST_NAME}
      required
      bind:value={name}
    />
    <fieldset aria-describedby={seasonHintId}>
      <legend>Growing season</legend>
      <MonthSquares {start} {end} />
      <Hint id={seasonHintId}>Usually your last spring frost to first fall frost.</Hint>
      <SeasonDate label="From" otherDate={end} bind:value={start} />
      <SeasonDate label="To" otherDate={start} bind:value={end} />
      {#if progress.status !== "ready" && progress.status !== "saving"}
        <Alert>{failureMessage(progress)}</Alert>
      {/if}
    </fieldset>
    <div class="actions">
      <Button
        type="button"
        variant="quiet"
        disabled={progress.status === "saving"}
        onclick={oncancel}
      >
        Cancel
      </Button>
      <Button type="submit" disabled={progress.status === "saving"}>
        {progress.status === "saving" ? "Saving…" : "Save garden"}
      </Button>
    </div>
  </form>
</PacketBack>

<style>
  form {
    flex: 1;
    display: grid;
    gap: var(--medium-space);
    align-content: space-between;
  }

  fieldset {
    display: grid;
    gap: var(--small-space);
    margin: 0;
    padding: 0;
    border: 0;
  }

  legend {
    padding: 0;
    font-weight: var(--bold);
  }

  .actions {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: var(--small-space);
  }
</style>
