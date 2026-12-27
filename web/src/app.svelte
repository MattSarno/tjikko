<script lang="ts">
  import { Layout } from "./features/layout";
  import { currentPath } from "./features/routing";
  import { findPage } from "./routes";

  const Page = $derived(findPage(currentPath()));
</script>

<Layout>
  <Page />
</Layout>
