import { postJson } from "../http";
import { isGarden, isInAccount, type Garden, type NewGarden } from "./garden";
import { savedGarden, saveGarden } from "./saved-garden";

export const GARDENS_ADDRESS = "/api/gardens";

const GARDEN_PROBLEMS = [
  "name-missing",
  "name-too-long",
  "name-has-control-characters",
  "start-not-allowed",
  "end-not-allowed",
  "dates-are-the-same",
  "today-not-allowed",
] as const;

export type GardenProblem = (typeof GARDEN_PROBLEMS)[number];

export type CreateGardenResult =
  | { status: "created"; garden: Garden }
  | { status: "already-saved"; garden: Garden }
  | { status: "refused"; problem: GardenProblem }
  | { status: "limited" }
  | { status: "account-full" }
  | { status: "unavailable" }
  | { status: "not-saved" };

export async function createGarden(newGarden: NewGarden, now: Date): Promise<CreateGardenResult> {
  const posted = await postJson(GARDENS_ADDRESS, { ...newGarden, today: localDate(now) });

  if (posted.status === "unavailable") return { status: "unavailable" };
  if (posted.response.status === 429) return { status: "limited" };
  if (posted.response.status === 409) return { status: "account-full" };
  if (posted.response.status === 400) return readProblem(posted.response);
  if (!posted.response.ok) return { status: "unavailable" };

  return keepGarden(posted.response);
}

function localDate(now: Date): string {
  const month = String(now.getMonth() + 1).padStart(2, "0");
  const day = String(now.getDate()).padStart(2, "0");

  return `${now.getFullYear()}-${month}-${day}`;
}

async function readProblem(response: Response): Promise<CreateGardenResult> {
  try {
    const body: unknown = await response.json();
    if (!hasGardenProblem(body)) return { status: "unavailable" };

    return { status: "refused", problem: body.problem };
  } catch {
    return { status: "unavailable" };
  }
}

function hasGardenProblem(body: unknown): body is { problem: GardenProblem } {
  return (
    typeof body === "object" &&
    body !== null &&
    "problem" in body &&
    GARDEN_PROBLEMS.some((problem) => problem === body.problem)
  );
}

async function keepGarden(response: Response): Promise<CreateGardenResult> {
  try {
    const garden: unknown = await response.json();
    if (!isGarden(garden)) return { status: "unavailable" };

    if (isInAccount(garden)) return { status: "created", garden };

    const saved = savedGarden();
    if (saved.status === "found") return { status: "already-saved", garden: saved.garden };

    const { status } = saveGarden(garden);
    return status === "saved" ? { status: "created", garden } : { status };
  } catch {
    return { status: "unavailable" };
  }
}
