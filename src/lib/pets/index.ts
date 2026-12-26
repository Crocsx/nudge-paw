/**
 * The pets. Nothing outside this folder knows how a pet is drawn, so one can
 * be swapped for a GIF, a video or anything else by changing its component.
 *
 * A pet component must:
 * - accept `PetProps` and look right for both poses,
 * - fill the width of its parent, with its feet on the bottom edge,
 * - face right (the walking direction) on a transparent background.
 */
import type { Component } from "svelte";
import Bunny from "./Bunny.svelte";
import Cat from "./Cat.svelte";
import Dino from "./Dino.svelte";
import Dog from "./Dog.svelte";
import Lizard from "./Lizard.svelte";
import Panda from "./Panda.svelte";
import type { CosmeticId } from "./cosmetics";

export type PetId = "cat" | "dog" | "bunny" | "panda" | "dino" | "lizard";
export type PetPose = "walk" | "idle";

export interface PetProps {
  pose: PetPose;
  /** What it wears. */
  outfit: CosmeticId[];
}

export const pets: Record<
  PetId,
  { name: string; component: Component<PetProps> }
> = {
  cat: { name: "Cat", component: Cat },
  dog: { name: "Dog", component: Dog },
  bunny: { name: "Bunny", component: Bunny },
  panda: { name: "Panda", component: Panda },
  dino: { name: "Dino", component: Dino },
  lizard: { name: "Lizard", component: Lizard },
};

export const petList = (Object.keys(pets) as PetId[]).map((id) => ({
  id,
  ...pets[id],
}));
