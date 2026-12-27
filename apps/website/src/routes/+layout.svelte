<script lang="ts">
  import "@fontsource/darumadrop-one/latin-400.css";
  import "@fontsource/zen-maru-gothic/latin-500.css";
  import "@fontsource/zen-maru-gothic/latin-700.css";
  import "./layout.css";
  import { resolve } from "$app/paths";
  import Taskbar from "$lib/components/Taskbar.svelte";
  import WalkingPet from "$lib/components/WalkingPet.svelte";
  import { ISSUES_URL, REPOSITORY_URL } from "$lib/config";

  let { children } = $props();
</script>

{@render children()}

<!-- Leaves room for the pet, so it never covers the last lines. -->
<footer
  class="mx-auto flex max-w-6xl flex-wrap gap-x-6 gap-y-2 px-5 pt-16 pb-72 sm:px-8"
>
  <a class="link" href={resolve("/privacy")}>Privacy policy</a>
  <a class="link" href={REPOSITORY_URL} rel="external">Source code</a>
  <a class="link" href={ISSUES_URL} rel="external">Report a problem</a>
</footer>

<WalkingPet />
<Taskbar />
