import { accountGardens } from "./account-gardens";
import { GARDENS_ADDRESS } from "./create-garden";
import { isSameGarden, isSavedToAccount, type Garden } from "./garden";
import { forgetGarden, savedGarden } from "./saved-garden";

export type DeleteResult =
  | { status: "deleted" }
  | { status: "wrong-name" }
  | { status: "signed-out" }
  | { status: "unavailable" };

export async function deleteGarden(
  garden: Garden,
  typedName: string,
  { mayBeSignedIn }: { mayBeSignedIn: boolean },
): Promise<DeleteResult> {
  if (lookOf(typedName) !== lookOf(garden.name)) return { status: "wrong-name" };

  if (isSavedToAccount(garden)) {
    const deleted = await deleteFromAccount(garden);
    if (deleted.status !== "deleted") return deleted;
  } else if (mayBeSignedIn) {
    const deleted = await deleteAccountCopy(garden);
    if (deleted.status === "unavailable") return deleted;
  }

  const browser = savedGarden();
  if (browser.status === "found" && isSameGarden(browser.garden, garden)) forgetGarden();

  return { status: "deleted" };
}

async function deleteAccountCopy(garden: Garden): Promise<DeleteResult> {
  const account = await accountGardens();
  if (account.status !== "loaded") return { status: account.status };

  const copy = account.gardens.find((saved) => isSameGarden(saved, garden));
  return copy ? deleteFromAccount(copy) : { status: "deleted" };
}

async function deleteFromAccount(garden: Garden): Promise<DeleteResult> {
  try {
    const response = await fetch(`${GARDENS_ADDRESS}/${garden.id}`, { method: "DELETE" });

    if (response.status === 401) return { status: "signed-out" };
    if (response.status !== 204) return { status: "unavailable" };

    return { status: "deleted" };
  } catch {
    return { status: "unavailable" };
  }
}

function lookOf(name: string): string {
  return name
    .normalize()
    .trim()
    .replace(/\s+/g, " ")
    .replace(/[‘’]/g, "'")
    .replace(/[“”]/g, '"')
    .toLowerCase();
}
