export type Season = { start: string; end: string };

export type NewGarden = { name: string; growingSeason: Season };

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
      seasons.map(({ start, end }) => [start, end]),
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
    isSeason(value.growingSeason) &&
    "seasons" in value &&
    Array.isArray(value.seasons) &&
    value.seasons.every(isSeason)
  );
}

function isSeason(value: unknown): value is Season {
  return (
    typeof value === "object" &&
    value !== null &&
    "start" in value &&
    typeof value.start === "string" &&
    "end" in value &&
    typeof value.end === "string"
  );
}
