<script lang="ts">
  import { ISSUES_URL, SITE_URL } from "$lib/config";
</script>

<svelte:head>
  <title>Privacy policy: Nudge Paw</title>
  <meta
    name="description"
    content="What Nudge Paw reads, where it is kept, and how to remove it."
  />
  <link rel="canonical" href="{SITE_URL}/privacy/" />
</svelte:head>

<main class="policy mx-auto max-w-3xl px-5 pt-16 sm:px-8">
  <h1 class="heading">Privacy policy</h1>
  <p>Last updated: 27 December 2026</p>
  <p>
    Nudge Paw is a desktop app that reminds you of the events in your calendar.
    It runs on your computer and has no server. The developer cannot see your
    calendar, your account or how you use the app.
  </p>

  <h2>What the app reads</h2>
  <ul>
    <li>
      <strong>Google Calendar, if you sign in with Google:</strong> the list of your
      calendars, and the events of the next 25 hours in the ones you have ticked.
      That includes titles, times, places, descriptions, meeting links and whether
      you declined. Access is read-only: the app cannot change anything.
    </li>
    <li>
      <strong>Outlook and Teams, if you sign in with Microsoft:</strong> the list
      of your calendars, and the events of the next 25 hours in your own ones. That
      includes the same details, and access is read-only too.
    </li>
    <li>
      <strong>Other calendars, if you add a link:</strong> the calendar behind that
      link.
    </li>
  </ul>

  <h2>What it is used for</h2>
  <p>
    Only to show you a reminder before an event and to open its meeting link
    when you choose to join. It is not used for advertising, sold, shared with
    anyone, or used to train AI models.
  </p>

  <h2>Where it is kept</h2>
  <ul>
    <li>Events are only held in memory, and are gone when the app closes.</li>
    <li>
      Your Google and Microsoft sign-ins and calendar links are kept in your
      system's keyring: Credential Manager on Windows, GNOME Keyring or KWallet
      on Linux.
    </li>
    <li>
      Your preferences, and the names of calendars added by link, are kept in a
      settings file on your computer.
    </li>
  </ul>

  <h2>How to remove it</h2>
  <p>
    Choose <strong>Disconnect</strong> in the settings. The app then deletes the
    sign-in. It also asks Google to withdraw its access, which you can do
    yourself in your
    <a class="link" href="https://myaccount.google.com/connections">
      Google account
    </a>. Microsoft does not let apps do that, so withdraw access in your
    <a class="link" href="https://account.live.com/consent/Manage">
      personal Microsoft account
    </a>
    or your
    <a class="link" href="https://myapps.microsoft.com">
      company's My Apps page
    </a>. <strong>Remove</strong> deletes a calendar link. Disconnect before you uninstall,
    because uninstalling may leave the keyring entries behind.
  </p>

  <h2>Google's rules</h2>
  <p>
    Nudge Paw's use and transfer of information received from Google APIs
    adheres to the
    <a
      class="link"
      href="https://developers.google.com/terms/api-services-user-data-policy"
    >
      Google API Services User Data Policy
    </a>, including the Limited Use requirements.
  </p>

  <h2>This website</h2>
  <p>
    It has no cookies, analytics or trackers. It is hosted on
    <a class="link" href="https://firebase.google.com/support/privacy">
      Firebase Hosting
    </a>, and downloads come from
    <a
      class="link"
      href="https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement"
    >
      GitHub
    </a>. Both may log your IP address.
  </p>

  <h2>Changes and questions</h2>
  <p>
    Changes to this policy appear on this page. For questions,
    <a class="link" href={ISSUES_URL} rel="external">
      open an issue on GitHub
    </a>.
  </p>
</main>

<style>
  .policy :is(p, ul) {
    margin-top: 1rem;
  }

  .policy h2 {
    margin-top: 2.5rem;
    font-size: 1.5rem;
    font-weight: 700;
  }

  .policy ul {
    padding-left: 1.25rem;
    list-style: disc;
  }

  .policy li + li {
    margin-top: 0.5rem;
  }
</style>
