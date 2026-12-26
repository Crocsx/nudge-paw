/**
 * What pets can wear. A cosmetic is a bit of SVG drawn around (0, 0), which is:
 * - head: the top of the head,
 * - face: the point between the eyes, which are at x = -14.5 and x = 14.5,
 * - neck: just under the chin.
 *
 * The rig moves it to the right place, so it fits every pet.
 */
import type { Component } from "svelte";
import type { PetId } from "..";
import AuroraScarf from "./AuroraScarf.svelte";
import Bamboo from "./Bamboo.svelte";
import Beanie from "./Beanie.svelte";
import Bell from "./Bell.svelte";
import Bone from "./Bone.svelte";
import BowTie from "./BowTie.svelte";
import Cactus from "./Cactus.svelte";
import Carrot from "./Carrot.svelte";
import Crown from "./Crown.svelte";
import Daisy from "./Daisy.svelte";
import Dumpling from "./Dumpling.svelte";
import Eggshell from "./Eggshell.svelte";
import Fish from "./Fish.svelte";
import Flames from "./Flames.svelte";
import Glasses from "./Glasses.svelte";
import Halo from "./Halo.svelte";
import Headphones from "./Headphones.svelte";
import HeartGlasses from "./HeartGlasses.svelte";
import Ladybug from "./Ladybug.svelte";
import Medal from "./Medal.svelte";
import Moustache from "./Moustache.svelte";
import Mushroom from "./Mushroom.svelte";
import PartyHat from "./PartyHat.svelte";
import Scarf from "./Scarf.svelte";
import Sprout from "./Sprout.svelte";
import Strawberry from "./Strawberry.svelte";
import TennisBall from "./TennisBall.svelte";
import Ufo from "./Ufo.svelte";
import Volcano from "./Volcano.svelte";
import WizardHat from "./WizardHat.svelte";
import Yarn from "./Yarn.svelte";

/** A pet wears at most one cosmetic per slot. */
export type Slot = "head" | "face" | "neck";

export type CosmeticId =
  | "scarf"
  | "daisy"
  | "glasses"
  | "beanie"
  | "bell"
  | "fish"
  | "tennis-ball"
  | "carrot"
  | "sprout"
  | "bow-tie"
  | "party-hat"
  | "heart-glasses"
  | "strawberry"
  | "moustache"
  | "medal"
  | "yarn"
  | "bone"
  | "mushroom"
  | "headphones"
  | "wizard-hat"
  | "crown"
  | "halo"
  | "aurora-scarf"
  | "flames"
  | "ufo"
  | "eggshell"
  | "volcano"
  | "ladybug"
  | "cactus"
  | "bamboo"
  | "dumpling";

interface Cosmetic {
  name: string;
  slot: Slot;
  component: Component;
  /** The middle of the drawing, to show it on its own. */
  center: [x: number, y: number];
  /** How many reminders it takes to unlock. */
  walks: number;
  /** Only for this pet. */
  pet?: PetId;
}

export const cosmetics: Record<CosmeticId, Cosmetic> = {
  scarf: {
    name: "Scarf",
    slot: "neck",
    component: Scarf,
    center: [0, 9],
    walks: 0,
  },
  daisy: {
    name: "Daisy",
    slot: "head",
    component: Daisy,
    center: [-20, 2],
    walks: 5,
  },
  glasses: {
    name: "Glasses",
    slot: "face",
    component: Glasses,
    center: [0, 0],
    walks: 15,
  },
  bell: {
    name: "Bell",
    slot: "neck",
    component: Bell,
    center: [0, 6],
    walks: 25,
  },
  beanie: {
    name: "Beanie",
    slot: "head",
    component: Beanie,
    center: [0, -9],
    walks: 50,
  },
  fish: {
    name: "Fish",
    slot: "head",
    component: Fish,
    center: [-1, -4],
    walks: 100,
    pet: "cat",
  },
  "tennis-ball": {
    name: "Ball",
    slot: "head",
    component: TennisBall,
    center: [0, -9],
    walks: 100,
    pet: "dog",
  },
  carrot: {
    name: "Carrot",
    slot: "head",
    component: Carrot,
    center: [-3, -4],
    walks: 100,
    pet: "bunny",
  },
  sprout: {
    name: "Sprout",
    slot: "head",
    component: Sprout,
    center: [0, -10],
    walks: 10,
  },
  "bow-tie": {
    name: "Bow tie",
    slot: "neck",
    component: BowTie,
    center: [2, 6],
    walks: 60,
  },
  "party-hat": {
    name: "Party hat",
    slot: "head",
    component: PartyHat,
    center: [0, -14],
    walks: 35,
  },
  "heart-glasses": {
    name: "Heart glasses",
    slot: "face",
    component: HeartGlasses,
    center: [0, 0],
    walks: 75,
  },
  strawberry: {
    name: "Strawberry",
    slot: "head",
    component: Strawberry,
    center: [0, -13],
    walks: 90,
  },
  moustache: {
    name: "Moustache",
    slot: "face",
    component: Moustache,
    center: [0.5, 9],
    walks: 125,
  },
  medal: {
    name: "Medal",
    slot: "neck",
    component: Medal,
    center: [2, 8],
    walks: 175,
  },
  yarn: {
    name: "Yarn",
    slot: "head",
    component: Yarn,
    center: [5, -7],
    walks: 200,
    pet: "cat",
  },
  bone: {
    name: "Bone",
    slot: "head",
    component: Bone,
    center: [0, -5],
    walks: 200,
    pet: "dog",
  },
  mushroom: {
    name: "Mushroom",
    slot: "head",
    component: Mushroom,
    center: [0, -11],
    walks: 200,
    pet: "bunny",
  },
  headphones: {
    name: "Headphones",
    slot: "head",
    component: Headphones,
    center: [-1.5, 12],
    walks: 150,
  },
  "wizard-hat": {
    name: "Wizard hat",
    slot: "head",
    component: WizardHat,
    center: [0, -13],
    walks: 250,
  },
  crown: {
    name: "Crown",
    slot: "head",
    component: Crown,
    center: [0, -9],
    walks: 500,
  },
  halo: {
    name: "Halo",
    slot: "head",
    component: Halo,
    center: [0, -14],
    walks: 300,
  },
  "aurora-scarf": {
    name: "Aurora scarf",
    slot: "neck",
    component: AuroraScarf,
    center: [0, 9],
    walks: 400,
  },
  flames: {
    name: "Flames",
    slot: "head",
    component: Flames,
    center: [0, -12],
    walks: 750,
  },
  ufo: {
    name: "Tiny UFO",
    slot: "head",
    component: Ufo,
    center: [0, -15],
    walks: 1000,
  },
  eggshell: {
    name: "Eggshell",
    slot: "head",
    component: Eggshell,
    center: [0, -10],
    walks: 100,
    pet: "dino",
  },
  volcano: {
    name: "Volcano",
    slot: "head",
    component: Volcano,
    center: [0, -13],
    walks: 200,
    pet: "dino",
  },
  ladybug: {
    name: "Ladybug",
    slot: "head",
    component: Ladybug,
    center: [2, -5],
    walks: 100,
    pet: "lizard",
  },
  cactus: {
    name: "Cactus",
    slot: "head",
    component: Cactus,
    center: [0, -15],
    walks: 200,
    pet: "lizard",
  },
  bamboo: {
    name: "Bamboo",
    slot: "head",
    component: Bamboo,
    center: [0, -8],
    walks: 100,
    pet: "panda",
  },
  dumpling: {
    name: "Dumpling",
    slot: "head",
    component: Dumpling,
    center: [0, -13],
    walks: 200,
    pet: "panda",
  },
};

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
