<script lang="ts">
  import Check from "@lucide/svelte/icons/check";
  import type { HTMLInputAttributes } from "svelte/elements";
  import { prefersReducedMotion } from "svelte/motion";
  import Hint from "./hint.svelte";

  type Props = Omit<HTMLInputAttributes, "type"> & {
    type?: "text" | "email";
    label: string;
    hint?: string;
    success?: string;
    error?: string;
  };

  let {
    label,
    hint,
    success,
    error,
    value = $bindable(""),
    ...inputAttributes
  }: Props = $props();

  let input: HTMLInputElement;

  const inputId = $props.id();
  const messageId = `${inputId}-message`;
  const message = $derived(error || success || hint);

  export function select() {
    input.focus();
    input.select();
  }

  export function jiggle() {
    if (prefersReducedMotion.current) return;

    const steps = [0, -8, 7, -5, 4, -2, 0].map((x) => ({ transform: `translateX(${x}px)` }));
    input.animate(steps, { duration: 400, easing: "ease-out" });
  }
</script>

<div class="field">
  <label for={inputId}>{label}</label>
  <input
    {...inputAttributes}
    id={inputId}
    bind:this={input}
    bind:value
    aria-invalid={error ? "true" : undefined}
    aria-describedby={message ? messageId : undefined}
  />
  {#if error}
    <p id={messageId} class="error" role="alert">{error}</p>
  {:else if success}
    <p id={messageId} class="success">
      <Check size="1em" aria-hidden="true" />
      {success}
    </p>
  {:else if hint}
    <Hint id={messageId}>{hint}</Hint>
  {/if}
</div>

<style>
  .field {
    display: grid;
    gap: var(--small-space);
  }

  label {
    font-weight: var(--bold);
  }

  input[aria-invalid="true"] {
    border-color: var(--error);
  }

  input[aria-invalid="true"]:focus-visible {
    outline-color: var(--error);
  }

  p {
    margin: 0;
    font-size: var(--small-font-size);
  }

  .success {
    display: flex;
    align-items: center;
    gap: var(--small-space);
    color: var(--accent);
  }

  .error {
    color: var(--error);
  }
</style>
