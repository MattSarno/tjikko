import { deleteGarden, type DeleteResult } from "./delete-garden";
import type { Garden } from "./garden";
import { moveToAccount } from "./move-to-account";

export type TakeOverResult =
  | { status: "deleted"; takenOverBy: Garden | null }
  | Exclude<DeleteResult, { status: "deleted" }>;

type Options = { mayBeSignedIn: boolean; ondeleted?: () => Promise<void> };

export async function deleteAndTakeOver(
  garden: Garden,
  typedName: string,
  { mayBeSignedIn, ondeleted }: Options,
): Promise<TakeOverResult> {
  const result = await deleteGarden(garden, typedName, { mayBeSignedIn });
  if (result.status !== "deleted") return result;

  await ondeleted?.();
  if (!mayBeSignedIn) return { status: "deleted", takenOverBy: null };

  const move = await moveToAccount();
  return { status: "deleted", takenOverBy: move.status === "moved" ? move.garden : null };
}
