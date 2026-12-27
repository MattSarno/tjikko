<script lang="ts">
  import { Alert, Button, Field } from "../design-system";
  import Countdown from "./countdown.svelte";
  import RetryAlert from "./retry-alert.svelte";
  import { signIn, type BadCodeReason } from "./sign-in";
  import { sendCode, type SentCode } from "./sign-in-codes";

  type Progress =
    | { status: "ready" }
    | { status: "checking" }
    | { status: "checking-limited"; retryAt: number | null }
    | { status: "checking-failed" }
    | { status: "sending" }
    | { status: "sending-limited" }
    | { status: "sending-failed" }
    | { status: "sent-again" };

  type Props = {
    email: string;
    sentCode: SentCode;
    onsent: (code: SentCode) => void;
    onsignedin: () => void;
    onchangeemail: () => void;
  };

  const BAD_CODE_MESSAGES: Record<BadCodeReason, string> = {
    "wrong": "That code doesn't match. Check the latest email and try again.",
    "expired": "That code has expired. Send a new code to keep going.",
    "too-many-tries": "Too many wrong tries for this code. Send a new code to keep going.",
  };

  let { email, sentCode, onsent, onsignedin, onchangeemail }: Props = $props();

  let field: Field;
  let code = $state("");
  let badCode = $state<BadCodeReason | null>(null);
  let progress = $state<Progress>({ status: "ready" });

  let nextCodeAt = $derived(sentCode.retryAt);

  const codeLength = $derived(sentCode.codeLength);
  const isBusy = $derived(progress.status === "checking" || progress.status === "sending");
  const needsNewCode = $derived(badCode === "expired" || badCode === "too-many-tries");

  function enterCode(typed: string) {
    const previousCode = code;
    code = typed.replace(/\D/g, "").slice(0, codeLength);

    if (code !== previousCode && code.length === codeLength) checkCode();
  }

  async function checkCode() {
    if (isBusy || needsNewCode) return;
    badCode = null;
    progress = { status: "checking" };

    const result = await signIn(email, code);

    if (result.status === "signed-in") {
      onsignedin();
    } else if (result.status === "bad-code") {
      badCode = result.reason;
      progress = { status: "ready" };
      field.select();
    } else if (result.status === "limited") {
      progress = { status: "checking-limited", retryAt: result.retryAt };
    } else {
      progress = { status: "checking-failed" };
    }
  }

  async function sendNewCode() {
    progress = { status: "sending" };

    const result = await sendCode(email);

    if (result.status === "sent") {
      code = "";
      badCode = null;
      progress = { status: "sent-again" };
      onsent(result);
      field.select();
    } else if (result.status === "too-many-codes") {
      progress = { status: "sending-limited" };
      nextCodeAt = result.retryAt;
    } else {
      progress = { status: "sending-failed" };
      nextCodeAt = result.retryAt;
    }
  }

  function allowNewCode() {
    nextCodeAt = null;
    if (progress.status === "sending-limited") progress = { status: "ready" };
  }

  function submit(event: SubmitEvent) {
    event.preventDefault();
    checkCode();
  }
</script>

<h1>Check your email</h1>
<p>
  We sent a {codeLength}-digit code to <strong>{email}</strong>. Keep this page open while you check.
</p>
<form onsubmit={submit}>
  <Field
    bind:this={field}
    label="Code"
    inputmode="numeric"
    autocomplete="one-time-code"
    pattern={`[0-9]{${codeLength}}`}
    title={`Enter all ${codeLength} digits`}
    required
    autofocus
    readonly={isBusy || needsNewCode}
    success={progress.status === "sent-again"
      ? "New code sent. Please note, older codes won't work."
      : undefined}
    error={badCode === null ? undefined : BAD_CODE_MESSAGES[badCode]}
    bind:value={() => code, enterCode}
  />
  {#if progress.status === "checking-limited"}
    <RetryAlert retryAt={progress.retryAt} onfinished={() => (progress = { status: "ready" })}>
      Too many tries.
    </RetryAlert>
  {:else if progress.status === "checking-failed"}
    <Alert>We couldn't check your code. Please try again.</Alert>
  {:else if progress.status === "sending-limited"}
    <Alert>Too many codes requested. Please wait and try again.</Alert>
  {:else if progress.status === "sending-failed"}
    <Alert>
      We couldn't send a new code. {nextCodeAt === null
        ? "Please try again."
        : "Please wait and try again."}
    </Alert>
  {/if}
  {#if !needsNewCode}
    <Button type="submit" disabled={isBusy}>
      {progress.status === "checking" ? "Checking…" : "Sign in"}
    </Button>
  {/if}
  <p class="hint">Didn't get it? Check your spam folder, or send a new code.</p>
  <Button
    type="button"
    variant={needsNewCode ? "primary" : "quiet"}
    disabled={isBusy || nextCodeAt !== null}
    onclick={sendNewCode}
  >
    {#if progress.status === "sending"}
      Sending…
    {:else if nextCodeAt !== null}
      Send a new code in <Countdown until={nextCodeAt} onfinished={allowNewCode} />
    {:else}
      Send a new code
    {/if}
  </Button>
  <Button type="button" variant="quiet" disabled={isBusy} onclick={onchangeemail}>
    Use a different email
  </Button>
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

  .hint {
    color: var(--muted-text);
    font-size: var(--small-font-size);
  }
</style>
