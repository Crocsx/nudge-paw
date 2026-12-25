/** Typed access to the Rust side (`src-tauri/src`). */
import { invoke } from "@tauri-apps/api/core";
import type { PetId } from "./pets";

export interface Settings {
  pet: PetId;
  leadMinutes: number;
}

export const getSettings = () => invoke<Settings>("get_settings");
export const savePreferences = (pet: PetId, leadMinutes: number) =>
  invoke<void>("save_preferences", { pet, leadMinutes });
export const getAutostart = () => invoke<boolean>("get_autostart");
export const setAutostart = (enabled: boolean) =>
  invoke<void>("set_autostart", { enabled });
