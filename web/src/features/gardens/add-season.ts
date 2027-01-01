import { postJson } from "../http";
import { isSavedToAccount, isSameGarden, type Garden } from "./garden";
import { isSeasonsResponse, type SeasonsResponse } from "./get-seasons";
import { savedGarden, saveGarden } from "./saved-garden";
import type { Season } from "./seasons";
import { timeZoneHeader } from "./time-zone";

export type AddSeasonResult =
  | ({ status: "added" } & SeasonsResponse)
  | { status: "signed-out" }
  | { status: "deleted" }
  | { status: "unavailable" }
  | { status: "not-saved" };

export async function addSeason(garden: Garden, season: Season): Promise<AddSeasonResult> {
  if (isSavedToAccount(garden)) return sendSeason(`/api/gardens/${garden.id}/seasons`, season);

  return addToBrowserGarden(garden, season);
}

async function addToBrowserGarden(garden: Garden, season: Season): Promise<AddSeasonResult> {
  const current = browserCopy(garden);
  if (!current) return { status: "deleted" };

  const { growingSeason, seasons } = current;
  const request = { growingSeason, seasons, seasonToAdd: season };
  const result = await sendSeason("/api/add-season-browser", request);
  if (result.status !== "added") return result;

  const latest = browserCopy(garden);
  if (!latest) return { status: "deleted" };

  const { status } = saveGarden({ ...latest, seasons: result.seasons });
  return status === "saved" ? result : { status };
}

function browserCopy(garden: Garden): Garden | null {
  const browser = savedGarden();
  if (browser.status === "none" || !isSameGarden(browser.garden, garden)) return null;

  return browser.garden;
}

async function sendSeason(address: string, request: object): Promise<AddSeasonResult> {
  const posted = await postJson(address, request, timeZoneHeader());

  if (posted.status === "unavailable") return { status: "unavailable" };
  if (posted.response.status === 401) return { status: "signed-out" };
  if (posted.response.status === 404) return { status: "deleted" };
  if (!posted.response.ok) return { status: "unavailable" };

  return readSeasons(posted.response);
}

async function readSeasons(response: Response): Promise<AddSeasonResult> {
  try {
    const body: unknown = await response.json();
    if (!isSeasonsResponse(body)) return { status: "unavailable" };

    return { status: "added", ...body };
  } catch {
    return { status: "unavailable" };
  }
}
