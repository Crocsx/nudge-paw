import type { PetId } from "@nudge-paw/pets";
import type { CosmeticId } from "@nudge-paw/pets/cosmetics";

/** The pet that walks along the bottom of the page. */
export const pet = $state<{
  id: PetId;
  outfit: CosmeticId[];
  /** Whether it is on the page, or was sent away. */
  out: boolean;
}>({ id: "panda", outfit: ["wizard-hat"], out: true });
