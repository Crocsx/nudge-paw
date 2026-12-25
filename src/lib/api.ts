/** Typed access to the Rust side (`src-tauri/src`). */
import { invoke } from "@tauri-apps/api/core";
import type { PetId } from "./pets";

export interface Settings {
  pet: PetId;
  leadMinutes: number;
}

export interface CalendarEvent {
  key: string;
  title: string;
  /** ISO date in UTC. */
  start: string;
  joinUrl: string | null;
}

export interface Reminder {
  event: CalendarEvent;
  pet: PetId;
}

export const getSettings = () => invoke<Settings>("get_settings");
export const savePreferences = (pet: PetId, leadMinutes: number) =>
  invoke<void>("save_preferences", { pet, leadMinutes });
export const getAutostart = () => invoke<boolean>("get_autostart");
export const setAutostart = (enabled: boolean) =>
  invoke<void>("set_autostart", { enabled });
export const testReminder = () => invoke<void>("test_reminder");

export const nextReminder = () => invoke<Reminder | null>("next_reminder");
/** Resolves to false when the reminder was dismissed on the way. */
export const walk = () => invoke<boolean>("walk");
export const setPaused = (paused: boolean) =>
  invoke<void>("set_paused", { paused });
export const dismiss = () => invoke<void>("dismiss");
export const join = () => invoke<void>("join");
