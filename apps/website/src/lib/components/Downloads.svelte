<script lang="ts">
  import { DOWNLOADS, RELEASES_URL } from "$lib/config";

  const systems = [
    { name: "Windows", files: DOWNLOADS.windows },
    { name: "Linux", files: DOWNLOADS.linux },
  ];
</script>

<div class="grid gap-4 md:grid-cols-2">
  {#each systems as { name, files: [main, ...others] } (name)}
    <div class="rounded-3xl bg-white p-6 sm:p-8">
      <h3 class="font-display text-4xl">{name}</h3>
      <a
        class="button mt-5"
        href="{RELEASES_URL}/download/{main.file}"
        rel="external"
      >
        Download for {name}
      </a>
      <p class="mt-4">
        {main.label}. Also as
        {#each others as { label, file }, i (file)}
          {i ? " or " : ""}<a
            class="link"
            href="{RELEASES_URL}/download/{file}"
            rel="external"
          >
            {label}
          </a>{/each}.
      </p>
    </div>
  {/each}
</div>
