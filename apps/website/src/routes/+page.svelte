<script lang="ts">
  import { resolve } from "$app/paths";
  import Downloads from "$lib/components/Downloads.svelte";
  import Wardrobe from "$lib/components/Wardrobe.svelte";
  import { RELEASES_URL, REPOSITORY_URL, SITE_URL } from "$lib/config";

  const description =
    "Nudge Paw sends a little pet across your screen a few minutes before each event in your calendar. Free for Windows and Linux.";

  const structuredData = {
    "@context": "https://schema.org",
    "@type": "SoftwareApplication",
    name: "Nudge Paw",
    description,
    url: `${SITE_URL}/`,
    image: `${SITE_URL}/og.png`,
    applicationCategory: "UtilitiesApplication",
    operatingSystem: "Windows, Linux",
    downloadUrl: RELEASES_URL,
    sameAs: REPOSITORY_URL,
    isAccessibleForFree: true,
    offers: { "@type": "Offer", price: "0", priceCurrency: "USD" },
    author: {
      "@type": "Person",
      "@id": "https://federicogiacomini.com/#person",
      name: "Federico Giacomini",
      url: "https://federicogiacomini.com/",
    },
    publisher: {
      "@type": "Organization",
      "@id": "https://ythlium.com/#organization",
      name: "Ythlium",
      url: "https://ythlium.com/",
    },
  };

  const moments = [
    {
      time: "9:55",
      title: "A pet walks in",
      text: "Five minutes before your meeting, or as early as you like. It strolls along the bottom of every screen you have.",
      color: "bg-butter",
    },
    {
      time: "9:57",
      title: "It waits for you",
      text: "Point at it and it stops. Everything around it stays clickable, so you can finish what you were doing.",
      color: "bg-leaf",
    },
    {
      time: "10:00",
      title: "You're in the meeting",
      text: "Join with one click when the event has a link. Otherwise dismiss the pet, or let it leave by itself.",
      color: "bg-tangerine",
    },
  ];

  // Svelte does not fill in values inside a script tag, so it is inserted as HTML.
  const jsonLd = `<script type="application/ld+json">${JSON.stringify(structuredData).replaceAll("<", "\\u003c")}</${"script"}>`;
</script>

<svelte:head>
  <title>Nudge Paw: a pet that walks you to your next meeting</title>
  <meta name="description" content={description} />
  <link rel="canonical" href="{SITE_URL}/" />
  <meta property="og:type" content="website" />
  <meta property="og:url" content="{SITE_URL}/" />
  <meta property="og:title" content="Nudge Paw" />
  <meta property="og:description" content={description} />
  <meta property="og:image" content="{SITE_URL}/og.png" />
  <meta name="twitter:card" content="summary_large_image" />
  {@html jsonLd}
</svelte:head>

<main class="mx-auto max-w-6xl px-5 sm:px-8">
  <header
    class="flex min-h-[calc(100svh-var(--taskbar))] flex-col justify-center pt-12 pb-56"
  >
    <h1
      class="font-display text-[clamp(3.5rem,11vw,8.5rem)] leading-[0.92] text-balance"
    >
      Your next meeting has paws
    </h1>
    <p class="mt-8 max-w-xl text-xl">
      Nudge Paw reads your calendar and sends a pet across your screen a few
      minutes before each event. Notifications are easy to miss. A panda in a
      wizard hat is not.
    </p>
    <div class="mt-8 flex flex-wrap items-center gap-x-6 gap-y-3">
      <a class="button" href="#download">Download Nudge Paw</a>
      <span>Free, for Windows and Linux</span>
    </div>
  </header>

  <section id="reminder" class="py-16">
    <h2 class="heading">Five minutes, start to finish</h2>
    <ol class="mt-10">
      {#each moments as { time, title, text, color } (time)}
        <li
          class="grid gap-x-6 gap-y-2 border-t-2 border-ink/20 pb-8 sm:grid-cols-[6rem_1fr]"
        >
          <time class="pt-2 font-bold tabular-nums">{time}</time>
          <div class="rounded-b-3xl p-6 sm:p-8 {color}">
            <h3 class="font-display text-4xl leading-none">{title}</h3>
            <p class="mt-3 max-w-xl">{text}</p>
          </div>
        </li>
      {/each}
    </ol>
  </section>

  <section id="wardrobe" class="py-16">
    <h2 class="heading">Every meeting earns a walk</h2>
    <p class="mt-5 mb-10 max-w-xl">
      Walks unlock things to wear. Try them all here; the pet at the bottom of
      the page changes with you.
    </p>
    <Wardrobe />
  </section>

  <section id="calendars" class="py-16">
    <h2 class="heading">Works with your calendar</h2>
    <dl class="mt-10 grid gap-x-10 gap-y-8 md:grid-cols-2">
      <div>
        <dt class="text-xl font-bold">Google Calendar</dt>
        <dd class="mt-2">
          Sign in with Google. It covers private and work calendars, and asks
          only to read them.
        </dd>
      </div>
      <div>
        <dt class="text-xl font-bold">Outlook and Teams</dt>
        <dd class="mt-2">
          Sign in with Microsoft, using a company or personal account. It also
          asks only to read your calendars.
        </dd>
      </div>
      <div>
        <dt class="text-xl font-bold">Most others</dt>
        <dd class="mt-2">
          Paste the calendar's private iCal link. No account needed.
        </dd>
      </div>
      <div>
        <dt class="text-xl font-bold">Your events stay with you</dt>
        <dd class="mt-2">
          Your computer talks to your calendar directly. We have no server and
          never see your events.
          <a class="link" href={resolve("/privacy")}>Privacy policy</a>
        </dd>
      </div>
    </dl>
  </section>

  <section id="download" class="py-16">
    <h2 class="heading mb-10">Bring one home</h2>
    <Downloads />
    <p class="mt-6 max-w-2xl">
      Windows may warn about an unknown publisher, because the app is not signed
      yet. Choose <strong>More info</strong>, then
      <strong>Run anyway</strong>.
    </p>
  </section>
</main>
