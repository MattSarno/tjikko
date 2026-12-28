<script lang="ts">
  import { AccountStatus } from "../accounts";
  import { homePath } from "../routing";
</script>

<header>
  <a href={homePath}>Tjikko</a>
  <AccountStatus />
</header>

<style>
  header {
    position: sticky;
    top: 0;
    z-index: 1;
    box-sizing: border-box;
    min-height: var(--header-height);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--medium-space);
    padding: var(--small-space) var(--large-space);
    border-bottom: var(--border-width) solid var(--line);
    background: var(--surface);
  }

  a {
    color: var(--text);
    font-size: var(--large-font-size);
    font-weight: var(--bold);
    text-decoration: none;
  }
</style>
