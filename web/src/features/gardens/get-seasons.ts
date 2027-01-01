import { postJson } from "../http";
import { isSavedToAccount, type Garden } from "./garden";
import { browserCopy } from "./saved-garden";
import { isSeason, type Season } from "./seasons";
import { timeZoneHeader } from "./time-zone";

export type SeasonsResponse = { seasons: Season[]; next: Season | null; today: string };

export type GetSeasonsResult =
  | ({ status: "loaded" } & SeasonsResponse)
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
    if (!isSeasonsResponse(body)) return { status: "unavailable" };

    return { status: "loaded", ...body };
  } catch {
    return { status: "unavailable" };
  }
}

async function askForSeasons(garden: Garden): Promise<Response | null> {
  if (isSavedToAccount(garden)) {
    return fetch(`/api/gardens/${garden.id}/seasons`, { headers: timeZoneHeader() });
  }

  const { growingSeason, seasons } = browserCopy(garden) ?? garden;
  const browserGarden = { growingSeason, seasons };
  const posted = await postJson("/api/get-seasons-browser", browserGarden, timeZoneHeader());

  return posted.status === "responded" ? posted.response : null;
}

export function isSeasonsResponse(body: unknown): body is SeasonsResponse {
  return (
    typeof body === "object" &&
    body !== null &&
    "seasons" in body &&
    Array.isArray(body.seasons) &&
    body.seasons.length > 0 &&
    body.seasons.every(isSeason) &&
    "next" in body &&
    (body.next === null || isSeason(body.next)) &&
    "today" in body &&
    typeof body.today === "string"
  );
}
