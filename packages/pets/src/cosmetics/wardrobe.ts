import type { PetId } from "..";
import { cosmetics, type CosmeticId } from ".";

export type Rarity = "common" | "rare" | "epic" | "legendary";

/** The longer it takes to unlock, the rarer it is. */
export function rarity(walks: number): Rarity {
  if (walks >= 300) return "legendary";
  if (walks >= 150) return "epic";
  return walks >= 50 ? "rare" : "common";
}

/** Everything a pet can wear, first unlocked first. */
export const wardrobe = (pet: PetId) =>
  (Object.keys(cosmetics) as CosmeticId[])
    .map((id) => ({ id, ...cosmetics[id] }))
    .filter((cosmetic) => !cosmetic.pet || cosmetic.pet === pet)
    .sort((a, b) => a.walks - b.walks);

/** Puts a cosmetic on in place of the one in its slot, or takes it off. */
export function toggle(outfit: CosmeticId[], id: CosmeticId): CosmeticId[] {
  if (outfit.includes(id)) return outfit.filter((worn) => worn !== id);
  const { slot } = cosmetics[id];
  return [...outfit.filter((worn) => cosmetics[worn].slot !== slot), id];
}
