/** Typed access to the Rust side (`src-tauri/src`). */
import { invoke } from "@tauri-apps/api/core";
import type { PetId } from "@nudge-paw/pets";
import type { CosmeticId } from "@nudge-paw/pets/cosmetics";

export interface Settings {
  pet: PetId;
  /** What each pet wears. */
  outfits: Partial<Record<PetId, CosmeticId[]>>;
  /** How many reminders were shown, which unlocks cosmetics. */
  walks: number;
  leadMinutes: number;
  /** ISO date; may be in the past. */
  mutedUntil: string | null;
}

/** Where the user can sign in. */
export type Service = "google" | "microsoft";

/** The user's own OAuth client: its ID, and what else the service needs. */
export type Client = { id: string } & Record<string, string>;

export interface AccountStatus {
  /** Whether signing in works without entering a client. */
  hasClient: boolean;
  connected: boolean;
  account: string | null;
  error: string | null;
}

export interface CalendarEvent {
  key: string;
  title: string;
  /** ISO date in UTC. */
  start: string;
  joinUrl: string | null;
}

export interface Status extends Record<Service, AccountStatus> {
  feeds: { id: string; name: string; error: string | null }[];
  nextEvent: CalendarEvent | null;
}

export interface Reminder {
  event: CalendarEvent;
  pet: PetId;
  outfit: CosmeticId[];
}

/** Sent to the overlay as `motion` while the pet is out. */
export interface Motion {
  facesLeft: boolean;
  resting: boolean;
}

export const getSettings = () => invoke<Settings>("get_settings");
export const savePreferences = (pet: PetId, leadMinutes: number) =>
  invoke<void>("save_preferences", { pet, leadMinutes });
export const setOutfit = (pet: PetId, outfit: CosmeticId[]) =>
  invoke<void>("set_outfit", { pet, outfit });
/** Without a duration it lasts until tomorrow. */
export const mute = (minutes: number | null) =>
  invoke<void>("mute", { minutes });
export const unmute = () => invoke<void>("unmute");
export const getStatus = () => invoke<Status>("get_status");
/** Uses the built-in or remembered client when none is given. */
export const connect = (service: Service, client: Client | null) =>
  invoke<boolean>("connect", { service, client });
export const cancelConnect = (service: Service) =>
  invoke<void>("cancel_connect", { service });
export const disconnect = (service: Service) =>
  invoke<void>("disconnect", { service });
export const addFeed = (link: string) => invoke<void>("add_feed", { link });
export const removeFeed = (id: string) => invoke<void>("remove_feed", { id });
export const getAutostart = () => invoke<boolean>("get_autostart");
export const setAutostart = (enabled: boolean) =>
  invoke<void>("set_autostart", { enabled });
export const testReminder = () => invoke<void>("test_reminder");

export const nextReminder = () => invoke<Reminder | null>("next_reminder");
/** Resolves when the reminder is over. */
export const walk = () => invoke<void>("walk");
/** Only these parts of the overlay take the mouse. */
export const setSolid = (
  areas: { x: number; y: number; width: number; height: number }[],
) => invoke<void>("set_solid", { areas });
export const setPaused = (paused: boolean) =>
  invoke<void>("set_paused", { paused });
export const dismiss = () => invoke<void>("dismiss");
export const join = () => invoke<void>("join");
