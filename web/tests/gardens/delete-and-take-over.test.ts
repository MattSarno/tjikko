import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { deleteAndTakeOver } from "../../src/features/gardens/delete-and-take-over";
import { savedGarden, saveGarden } from "../../src/features/gardens/saved-garden";

const BACKYARD = {
  browserId: "backyard",
  name: "Backyard",
  growingSeason: { start: "05-15", end: "10-01" },
  seasons: [{ startsOn: "2027-05-15", endsOn: "2027-10-01" }],
};
const PATIO = { ...BACKYARD, browserId: "patio", name: "Patio" };
const ACCOUNT_BACKYARD = { id: 7, ...BACKYARD };
const ACCOUNT_PATIO = { id: 8, ...PATIO };

const SIGNED_IN = { mayBeSignedIn: true };
const NEVER_SIGNED_IN = { mayBeSignedIn: false };

beforeEach(() => {
  vi.stubGlobal("localStorage", emptyStorage());
});

afterEach(() => {
  vi.unstubAllGlobals();
});

test("waiting browser garden takes the deleted one's place", async () => {
  saveGarden(PATIO);
  const requests = serverAnswers({
    DELETE: new Response(null, { status: 204 }),
    POST: Response.json(ACCOUNT_PATIO),
  });

  const result = await deleteAndTakeOver(ACCOUNT_BACKYARD, "Backyard", SIGNED_IN);

  expect(result).toEqual({ status: "deleted", takenOverBy: ACCOUNT_PATIO });
  expect(requests).toEqual(["DELETE /api/gardens/7", "POST /api/gardens"]);
  expect(savedGarden()).toEqual({ status: "none" });
});

test("gardener is shown the delete before the waiting garden is saved", async () => {
  saveGarden(PATIO);
  const steps = serverAnswers({
    DELETE: new Response(null, { status: 204 }),
    POST: Response.json(ACCOUNT_PATIO),
  });
  const ondeleted = async () => {
    await Promise.resolve();
    steps.push("shown");
  };

  await deleteAndTakeOver(ACCOUNT_BACKYARD, "Patio", { ...SIGNED_IN, ondeleted });
  expect(steps).toEqual([]);

  await deleteAndTakeOver(ACCOUNT_BACKYARD, "Backyard", { ...SIGNED_IN, ondeleted });
  expect(steps).toEqual(["DELETE /api/gardens/7", "shown", "POST /api/gardens"]);
});

test("nothing takes over when no garden is waiting", async () => {
  serverAnswers({ DELETE: new Response(null, { status: 204 }) });

  const result = await deleteAndTakeOver(ACCOUNT_BACKYARD, "Backyard", SIGNED_IN);

  expect(result).toEqual({ status: "deleted", takenOverBy: null });
});

test("nothing takes over unless the garden was deleted", async () => {
  saveGarden(PATIO);
  const requests = serverAnswers({
    DELETE: new Response(null, { status: 500 }),
    POST: Response.json(ACCOUNT_PATIO),
  });

  const wrongName = await deleteAndTakeOver(ACCOUNT_BACKYARD, "Patio", SIGNED_IN);
  expect(wrongName).toEqual({ status: "wrong-name" });
  expect(requests).toEqual([]);

  const failed = await deleteAndTakeOver(ACCOUNT_BACKYARD, "Backyard", SIGNED_IN);
  expect(failed).toEqual({ status: "unavailable" });
  expect(requests).toEqual(["DELETE /api/gardens/7"]);

  expect(savedGarden()).toEqual({ status: "found", garden: PATIO });
});

test("garden still counts as deleted when the waiting one can't be saved", async () => {
  saveGarden(PATIO);

  for (const POST of [new Response(null, { status: 500 }), Response.json(PATIO)]) {
    serverAnswers({ DELETE: new Response(null, { status: 204 }), POST });

    const result = await deleteAndTakeOver(ACCOUNT_BACKYARD, "Backyard", SIGNED_IN);

    expect(result).toEqual({ status: "deleted", takenOverBy: null });
    expect(savedGarden()).toEqual({ status: "found", garden: PATIO });
  }
});

test("never signed-in gardener's garden is not sent to the server", async () => {
  saveGarden(PATIO);
  const requests = serverAnswers({ POST: Response.json(PATIO) });

  const result = await deleteAndTakeOver(BACKYARD, "Backyard", NEVER_SIGNED_IN);

  expect(result).toEqual({ status: "deleted", takenOverBy: null });
  expect(requests).toEqual([]);
  expect(savedGarden()).toEqual({ status: "found", garden: PATIO });
});

function serverAnswers(answers: Record<string, Response>): string[] {
  const requests: string[] = [];

  vi.stubGlobal("fetch", async (address: string, { method }: { method: string }) => {
    requests.push(`${method} ${address}`);
    return answers[method].clone();
  });

  return requests;
}

function emptyStorage() {
  const items = new Map<string, string>();

  return {
    getItem: (key: string) => items.get(key) ?? null,
    setItem: (key: string, value: string) => void items.set(key, value),
    removeItem: (key: string) => void items.delete(key),
  };
}
