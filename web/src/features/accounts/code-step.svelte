<script lang="ts">
  import { Alert, Button, Field } from "../design-system";
  import { signIn } from "./sign-in";

  type Props = { email: string; onsignedin: () => void; onchangeemail: () => void };

  let { email, onsignedin, onchangeemail }: Props = $props();

  const CODE_LENGTH = 6;

  let code = $state("");
  let progress = $state<"ready" | "checking" | "bad-code" | "unavailable">("ready");

  function enterCode(typed: string) {
    const wasIncomplete = code.length < CODE_LENGTH;
    code = typed.replace(/\D/g, "").slice(0, CODE_LENGTH);

    if (wasIncomplete && code.length === CODE_LENGTH) checkCode();
  }

  async function checkCode() {
    if (progress === "checking") return;
    progress = "checking";

    const result = await signIn(email, code);

    if (result.status === "signed-in") {
      onsignedin();
    } else {
      progress = result.status;
    }
  }

  function submit(event: SubmitEvent) {
    event.preventDefault();
    checkCode();
  }
</script>

<h1>Check your email</h1>
<p>We sent a {CODE_LENGTH}-digit code to <strong>{email}</strong>.</p>
<form onsubmit={submit}>
  <Field
    label="Code"
    inputmode="numeric"
    autocomplete="one-time-code"
    pattern={`[0-9]{${CODE_LENGTH}}`}
    title={`Enter all ${CODE_LENGTH} digits`}
    required
    autofocus
    readonly={progress === "checking"}
    error={progress === "bad-code" ? "That code didn't work. Check it and try again." : undefined}
    bind:value={() => code, enterCode}
  />
  {#if progress === "unavailable"}
    <Alert variant="error">We couldn't check your code. Please try again.</Alert>
  {/if}
  <Button type="submit" disabled={progress === "checking"}>
    {progress === "checking" ? "Checking…" : "Sign in"}
  </Button>
  <Button type="button" variant="quiet" onclick={onchangeemail}>Use a different email</Button>
</form>

<style>
  h1,
  p {
    margin: 0;
  }

  form {
    display: grid;
    gap: var(--medium-space);
  }
</style>
