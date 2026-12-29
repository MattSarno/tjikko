import type { AccountGardens } from "./account-gardens";
import type { Garden } from "./garden";
import type { SavedGarden } from "./saved-garden";

export type GardenToShow =
  | { status: "found"; garden: Garden }
  | { status: "loading" }
  | { status: "unavailable" }
  | { status: "none" };

export function gardenToShow(
  account: AccountGardens | { status: "loading" },
  browser: SavedGarden,
  { mayBeSignedIn }: { mayBeSignedIn: boolean },
): GardenToShow {
  if (account.status === "loaded" && account.gardens.length > 0) {
    return { status: "found", garden: account.gardens[0] };
  }

  if (browser.status === "found") {
    return { status: "found", garden: browser.garden };
  }

  const isUnknown = account.status === "loading" || account.status === "unavailable";
  if (isUnknown && mayBeSignedIn) return { status: account.status };

  return { status: "none" };
}
