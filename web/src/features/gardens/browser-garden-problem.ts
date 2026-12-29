import type { AccountGardens } from "./account-gardens";
import { isSameGarden } from "./garden";
import type { SavedGarden } from "./saved-garden";

export type BrowserGardenProblem = "not-saved" | "account-full";

export function browserGardenProblem(
  account: AccountGardens | { status: "loading" },
  browser: SavedGarden,
  { mayBeSignedIn }: { mayBeSignedIn: boolean },
): BrowserGardenProblem | null {
  if (browser.status === "none") return null;
  if (account.status === "unavailable") return mayBeSignedIn ? "not-saved" : null;
  if (account.status !== "loaded") return null;

  if (account.gardens.length === 0) return "not-saved";
  if (account.gardens.some((garden) => isSameGarden(garden, browser.garden))) return null;

  return "account-full";
}
