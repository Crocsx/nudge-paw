/** Helpers that know nothing about the page. */

export const between = ([low, high]: readonly [number, number]) =>
  low + Math.random() * (high - low);

export const clamp = (value: number, low: number, high: number) =>
  Math.min(Math.max(value, low), Math.max(low, high));
