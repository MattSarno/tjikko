import { postJson } from "../http";
import { GARDENS_ADDRESS } from "./create-garden";
import { isGarden, isSavedToAccount, type Garden } from "./garden";
import { forgetGarden, savedGarden } from "./saved-garden";
import { timeZoneHeader } from "./time-zone";

export type MoveResult =
  | { status: "moved"; garden: Garden }
  | { status: "nothing-to-move" }
  | { status: "signed-out" }
  | { status: "account-full" }
  | { status: "unavailable" };

export async function moveToAccount(): Promise<MoveResult> {
  const browser = savedGarden();
  if (browser.status === "none") return { status: "nothing-to-move" };

  const posted = await postJson(GARDENS_ADDRESS, browser.garden, timeZoneHeader());
  if (posted.status === "unavailable") return { status: "unavailable" };
  if (posted.response.status === 409) return { status: "account-full" };
  if (!posted.response.ok) return { status: "unavailable" };

  return finishMove(posted.response);
}

async function finishMove(response: Response): Promise<MoveResult> {
  try {
    const garden: unknown = await response.json();
    if (!isGarden(garden)) return { status: "unavailable" };
    if (!isSavedToAccount(garden)) return { status: "signed-out" };

    forgetGarden();
    return { status: "moved", garden };
  } catch {
    return { status: "unavailable" };
  }
}
