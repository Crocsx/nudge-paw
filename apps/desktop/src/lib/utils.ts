/** Helpers that know nothing about the app. */

const TIME: Intl.DateTimeFormatOptions = { hour: "numeric", minute: "2-digit" };

export const wait = (ms: number) =>
  new Promise<void>((resolve) => setTimeout(resolve, ms));

/** Takes an ISO date, like `formatDayTime`. */
export const formatTime = (date: string) =>
  new Date(date).toLocaleTimeString([], TIME);

export const formatDayTime = (date: string) =>
  new Date(date).toLocaleString([], { weekday: "short", ...TIME });

/** "in 5 min", or "now" from the start on. */
export function countdown(date: string, now: number) {
  const minutes = Math.ceil((Date.parse(date) - now) / 60_000);
  return minutes > 0 ? `in ${minutes} min` : "now";
}
