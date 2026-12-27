<script lang="ts">
  import { Alert, Button, Field } from "../design-system";
  import { sendCode } from "./sign-in-codes";

  let { onsent }: { onsent: (email: string, codeLength: number) => void } = $props();

  let email = $state("");
  let progress = $state<"ready" | "sending" | "failed">("ready");

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    progress = "sending";

    const code = await sendCode(email);

    if (code.status === "sent") {
      onsent(email, code.codeLength);
    } else {
      progress = "failed";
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
  {#if progress === "failed"}
    <Alert variant="error">We couldn't send your code. Please try again.</Alert>
  {/if}
  <Button type="submit" disabled={progress === "sending"}>
    {progress === "sending" ? "Sending…" : "Send code"}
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
