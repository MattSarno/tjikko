<script module lang="ts">
  export const path = "/sign-in";
</script>

<script lang="ts">
  import { Card } from "../design-system";
  import { homePath } from "../routing";
  import CodeStep from "./code-step.svelte";
  import { currentSession, refreshSession } from "./current-session.svelte";
  import EmailStep from "./email-step.svelte";
  import type { SentCode } from "./sign-in-codes";

  let email = $state("");
  let sentCode = $state<SentCode | null>(null);

  $effect(() => {
    let isOutdated = false;

    void currentSession().then((session) => {
      if (!isOutdated && session.status === "signed-in") goHome();
    });

    return () => {
      isOutdated = true;
    };
  });

  function finish() {
    refreshSession();
    goHome();
  }

  function goHome() {
    location.replace(homePath);
  }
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
        {#if sentCode === null}
          <EmailStep bind:email onsent={(code) => (sentCode = code)} />
        {:else}
          <CodeStep
            {email}
            {sentCode}
            onsent={(code) => (sentCode = code)}
            onsignedin={finish}
            onchangeemail={() => (sentCode = null)}
          />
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
