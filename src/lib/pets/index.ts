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
import Cat from "./Cat.svelte";
import Dog from "./Dog.svelte";

export type PetId = "cat" | "dog";
export type PetPose = "walk" | "idle";

export interface PetProps {
  pose: PetPose;
}

export const pets: Record<
  PetId,
  { name: string; component: Component<PetProps> }
> = {
  cat: { name: "Cat", component: Cat },
  dog: { name: "Dog", component: Dog },
};

export const petList = (Object.keys(pets) as PetId[]).map((id) => ({
  id,
  ...pets[id],
}));
