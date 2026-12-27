/** The fixed values of the pages. Values only: helpers go to `utils.ts`. */

/** Where the user can sign in, and what their own client needs besides an ID. */
export const SERVICES = [
  {
    id: "google",
    name: "Google",
    origin: "your own Google Cloud project",
    extra: { name: "secret", label: "Client secret", type: "password" },
  },
  {
    id: "microsoft",
    name: "Microsoft",
    origin: "an app registered in Microsoft Entra",
    extra: {
      name: "tenant",
      label: "Tenant ID (if the app is for one organization)",
      type: "text",
    },
  },
] as const;

export const LEAD_MINUTES = [0, 1, 2, 5, 10, 15, 30];

/** Without minutes it lasts until tomorrow. */
export const MUTE_OPTIONS = [
  { label: "30 min", minutes: 30 },
  { label: "1 hour", minutes: 60 },
  { label: "2 hours", minutes: 120 },
  { label: "Until tomorrow", minutes: null },
];

/** Covers the transitions of the overlay's stage. */
export const TRANSITION_MS = 900;

/** How long the pet waits for a mouse that rests on it. */
export const MAX_PAUSE_MS = 8000;

/** Long enough to move the mouse from the pet to its speech bubble. */
export const RESUME_MS = 600;
