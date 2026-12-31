export type GrowingSeason = { start: string; end: string };

export type Season = { startsOn: string; endsOn: string };

export type NewGarden = { name: string; growingSeason: GrowingSeason };

export type Garden = NewGarden & { id?: number; seasons: Season[] };

export function isInAccount(garden: Garden): boolean {
  return garden.id !== undefined;
}

export function isSameGarden(one: Garden, other: Garden): boolean {
  const contents = ({ name, growingSeason, seasons }: Garden) =>
    JSON.stringify([
      name,
      growingSeason.start,
      growingSeason.end,
      seasons.map(({ startsOn, endsOn }) => [startsOn, endsOn]),
    ]);

  return contents(one) === contents(other);
}

export function isGarden(value: unknown): value is Garden {
  return (
    typeof value === "object" &&
    value !== null &&
    (!("id" in value) || typeof value.id === "number") &&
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

function isSeason(value: unknown): value is Season {
  return (
    typeof value === "object" &&
    value !== null &&
    "startsOn" in value &&
    typeof value.startsOn === "string" &&
    "endsOn" in value &&
    typeof value.endsOn === "string"
  );
}
