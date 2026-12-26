<script lang="ts">
  import { Alert, Button, Field } from "../design-system";
  import LimitAlert from "./limit-alert.svelte";
  import { sendCode, type SentCode } from "./sign-in-codes";

  type Progress =
    | { status: "ready" }
    | { status: "sending" }
    | Exclude<SentCode, { status: "sent" }>;

  let { onsent }: { onsent: (email: string, codeLength: number) => void } = $props();

  let email = $state("");
  let progress = $state<Progress>({ status: "ready" });

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    progress = { status: "sending" };

    const code = await sendCode(email);

    if (code.status === "sent") {
      onsent(email, code.codeLength);
    } else {
      progress = code;
    }
  }
</script>

<h1>Sign in</h1>
<form onsubmit={submit}>
  <Field
    label="Email"
    type="email"
    autocomplete="email"
    required
    hint="We'll email you a sign-in code. No password needed."
    bind:value={email}
  />
  {#if progress.status === "too-many-codes"}
    <LimitAlert retryAt={progress.retryAt} onfinished={() => (progress = { status: "ready" })}>
      Too many codes requested.
    </LimitAlert>
  {:else if progress.status === "unavailable"}
    <Alert variant="error">We couldn't send your code. Please try again.</Alert>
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
