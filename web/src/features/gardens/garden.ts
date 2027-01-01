import { isSeason, type Season } from "./seasons";

export type GrowingSeason = { start: string; end: string };

export type NewGarden = { browserId: string; name: string; growingSeason: GrowingSeason };

export type Garden = NewGarden & { id?: number; seasons: Season[] };

export function isSavedToAccount(garden: Garden): boolean {
  return garden.id !== undefined;
}

export function isSameGarden(one: Garden, other: Garden): boolean {
  return one.browserId === other.browserId;
}

export function isGarden(value: unknown): value is Garden {
  return (
    typeof value === "object" &&
    value !== null &&
    (!("id" in value) || typeof value.id === "number") &&
    "browserId" in value &&
    typeof value.browserId === "string" &&
    "name" in value &&
    typeof value.name === "string" &&
    "growingSeason" in value &&
    isGrowingSeason(value.growingSeason) &&
    "seasons" in value &&
    Array.isArray(value.seasons) &&
    value.seasons.every(isSeason)
  );
}

function isGrowingSeason(value: unknown): value is GrowingSeason {
  return (
    typeof value === "object" &&
    value !== null &&
    "start" in value &&
    typeof value.start === "string" &&
    "end" in value &&
    typeof value.end === "string"
  );
}
