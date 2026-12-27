<script lang="ts">
  import { Button, Field } from "../design-system";
  import RetryAlert from "./retry-alert.svelte";
  import { sendCode, type SendCodeResult, type SentCode } from "./sign-in-codes";

  type Progress =
    | { status: "ready" }
    | { status: "sending" }
    | Exclude<SendCodeResult, SentCode>;

  type Props = { email: string; onsent: (code: SentCode) => void };

  let { email = $bindable(), onsent }: Props = $props();

  let field: Field;
  let progress = $state<Progress>({ status: "ready" });

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    progress = { status: "sending" };

    const result = await sendCode(email);

    if (result.status === "sent") {
      onsent(result);
    } else {
      progress = result;
      if (result.status === "impossible-email") field.select();
    }
  }
</script>

<h1>Sign in</h1>
<form onsubmit={submit}>
  <Field
    bind:this={field}
    label="Email"
    type="email"
    autocomplete="email"
    required
    hint="We'll email you a sign-in code. No password needed."
    error={progress.status === "impossible-email"
      ? "That email doesn't look right. Check it and try again."
      : undefined}
    bind:value={email}
  />
  {#if progress.status === "too-many-codes"}
    <RetryAlert retryAt={progress.retryAt} onfinished={() => (progress = { status: "ready" })}>
      Too many codes requested.
    </RetryAlert>
  {:else if progress.status === "unavailable"}
    <RetryAlert retryAt={progress.retryAt} onfinished={() => (progress = { status: "ready" })}>
      We couldn't send your code.
    </RetryAlert>
  {/if}
  <Button type="submit" disabled={progress.status === "sending"}>
    {progress.status === "sending" ? "Sending…" : "Send code"}
  </Button>
</form>
<p>New here? Entering your email creates your account.</p>

<style>
  h1 {
    margin: 0;
  }

  form {
    display: grid;
    gap: var(--medium-space);
  }

  p {
    margin: 0;
    color: var(--muted-text);
    font-size: var(--small-font-size);
  }
</style>
