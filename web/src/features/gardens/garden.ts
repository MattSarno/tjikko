export type Season = { start: string; end: string };

export type NewGarden = { name: string; growingSeason: Season };

export type Garden = NewGarden & { seasons: Season[] };

export function isGarden(value: unknown): value is Garden {
  return (
    typeof value === "object" &&
    value !== null &&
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
