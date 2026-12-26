<script module lang="ts">
  export const path = "/sign-in";
</script>

<script lang="ts">
  import { Alert, Card } from "../design-system";
  import EmailStep from "./email-step.svelte";

  let sentTo = $state<string | null>(null);
</script>

<svelte:head>
  <title>Sign in - Tjikko</title>
</svelte:head>

<div class="page">
  <Card>
    <div class="panels">
      <aside>
        <h2>Keep your gardens on every device.</h2>
        <p>Sign in with your email. There's no password to remember.</p>
      </aside>
      <div class="step">
        {#if sentTo === null}
          <EmailStep onsent={(email) => (sentTo = email)} />
        {:else}
          <Alert variant="notice">We sent a 6-digit code to {sentTo}.</Alert>
        {/if}
      </div>
    </div>
  </Card>
</div>

<style>
  .page {
    max-width: 57rem;
    margin: 0 auto;
  }

  .panels {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    gap: var(--large-space);
  }

  aside {
    display: grid;
    align-content: center;
    gap: var(--small-space);
    padding: var(--large-space);
    border-radius: var(--control-radius);
    background: var(--banner-background);
    color: var(--on-banner);
  }

  h2,
  p {
    margin: 0;
  }

  .step {
    display: grid;
    align-content: start;
    gap: var(--medium-space);
    padding: var(--large-space) 0;
    overflow-wrap: anywhere;
  }

  @media (max-width: 54rem) {
    .page {
      max-width: 30rem;
    }

    .panels {
      grid-template-columns: minmax(0, 1fr);
    }

    .step {
      padding: 0;
    }
  }

  @media (max-width: 35rem) {
    aside {
      display: none;
    }
  }
</style>
