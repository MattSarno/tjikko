import { postJson } from "../http";
import type { Garden } from "./garden";
import { isSeason, type Season } from "./seasons";
import { timeZoneHeader } from "./time-zone";

export type GetSeasonsResult =
  | { status: "loaded"; seasons: Season[]; today: string }
  | { status: "signed-out" }
  | { status: "deleted" }
  | { status: "unavailable" };

export async function getSeasons(garden: Garden): Promise<GetSeasonsResult> {
  try {
    const response = await askForSeasons(garden);

    if (response?.status === 401) return { status: "signed-out" };
    if (response?.status === 404) return { status: "deleted" };
    if (!response?.ok) return { status: "unavailable" };

    const body: unknown = await response.json();
    if (!hasSeasons(body)) return { status: "unavailable" };

    return { status: "loaded", seasons: body.seasons, today: body.today };
  } catch {
    return { status: "unavailable" };
  }
}

async function askForSeasons({ id, growingSeason, seasons }: Garden): Promise<Response | null> {
  if (id !== undefined) {
    return fetch(`/api/gardens/${id}/seasons`, { headers: timeZoneHeader() });
  }

  const browserGarden = { growingSeason, seasons };
  const posted = await postJson("/api/get-seasons-browser", browserGarden, timeZoneHeader());

  return posted.status === "responded" ? posted.response : null;
}

function hasSeasons(body: unknown): body is { seasons: Season[]; today: string } {
  return (
    typeof body === "object" &&
    body !== null &&
    "seasons" in body &&
    Array.isArray(body.seasons) &&
    body.seasons.length > 0 &&
    body.seasons.every(isSeason) &&
    "today" in body &&
    typeof body.today === "string"
  );
}
