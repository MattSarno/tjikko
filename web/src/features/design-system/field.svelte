<script lang="ts">
  import Check from "@lucide/svelte/icons/check";
  import type { HTMLInputAttributes } from "svelte/elements";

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
  {#if message}
    <p id={messageId} class:error class:success={success && !error}>
      {#if success && !error}
        <Check size="1em" aria-hidden="true" />
      {/if}
      {message}
    </p>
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

  input {
    box-sizing: border-box;
    width: 100%;
    padding: var(--small-space) var(--medium-space);
    border: var(--border-width) solid var(--muted-text);
    border-radius: var(--control-radius);
    background: var(--surface);
    color: var(--text);
    font: inherit;
  }

  input[aria-invalid="true"] {
    border-color: var(--error);
  }

  p {
    margin: 0;
    color: var(--muted-text);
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
