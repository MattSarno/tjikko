<script lang="ts">
  import { Alert, Button, Field } from "../design-system";
  import { signIn } from "./sign-in";

  type Props = {
    email: string;
    codeLength: number;
    onsignedin: () => void;
    onchangeemail: () => void;
  };

  let { email, codeLength, onsignedin, onchangeemail }: Props = $props();

  let code = $state("");
  let progress = $state<"ready" | "checking" | "bad-code" | "unavailable">("ready");

  function enterCode(typed: string) {
    const wasIncomplete = code.length < codeLength;
    code = typed.replace(/\D/g, "").slice(0, codeLength);

    if (wasIncomplete && code.length === codeLength) checkCode();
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
<p>We sent a {codeLength}-digit code to <strong>{email}</strong>.</p>
<form onsubmit={submit}>
  <Field
    label="Code"
    inputmode="numeric"
    autocomplete="one-time-code"
    pattern={`[0-9]{${codeLength}}`}
    title={`Enter all ${codeLength} digits`}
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
