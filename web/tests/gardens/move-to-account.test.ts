import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { moveToAccount } from "../../src/features/gardens/move-to-account";
import { savedGarden, saveGarden } from "../../src/features/gardens/saved-garden";

const GARDEN = {
  browserId: "backyard",
  name: "Backyard",
  growingSeason: { start: "05-15", end: "10-01" },
  seasons: [{ startsOn: "2024-05-15", endsOn: "2024-10-01" }],
};
const ACCOUNT_GARDEN = { id: 1, ...GARDEN };

beforeEach(() => {
  vi.stubGlobal("localStorage", emptyStorage());
});

afterEach(() => {
  vi.unstubAllGlobals();
});

test("browser's garden moves to the account just as it is", async () => {
  saveGarden(GARDEN);
  const server = serverAnswers(Response.json(ACCOUNT_GARDEN));

  expect(await moveToAccount()).toEqual({ status: "moved", garden: ACCOUNT_GARDEN });
  expect(savedGarden()).toEqual({ status: "none" });

  const [address, request] = server.mock.calls[0];
  expect(address).toBe("/api/gardens");
  expect(request?.method).toBe("POST");
  expect(JSON.parse(String(request?.body))).toEqual(GARDEN);
});

test("browser keeps its garden unless the account has it", async () => {
  saveGarden(GARDEN);
  const answers = [
    { answer: Response.json(GARDEN), status: "signed-out" },
    { answer: Response.json({ problem: "account-full" }, { status: 409 }), status: "account-full" },
    { answer: Response.json({ problem: "name-missing" }, { status: 400 }), status: "unavailable" },
    { answer: new Response(null, { status: 429 }), status: "unavailable" },
    { answer: new Response(null, { status: 500 }), status: "unavailable" },
    { answer: new Response("<html>"), status: "unavailable" },
    { answer: Response.json({ id: 1 }), status: "unavailable" },
  ];

  for (const { answer, status } of answers) {
    serverAnswers(answer);

    expect(await moveToAccount()).toEqual({ status });
    expect(savedGarden(), status).toEqual({ status: "found", garden: GARDEN });
  }

  vi.stubGlobal("fetch", vi.fn().mockRejectedValue(new TypeError("offline")));

  expect(await moveToAccount()).toEqual({ status: "unavailable" });
  expect(savedGarden(), "offline").toEqual({ status: "found", garden: GARDEN });
});

test("nothing is sent when the browser has no garden", async () => {
  const server = serverAnswers(Response.json(ACCOUNT_GARDEN));

  expect(await moveToAccount()).toEqual({ status: "nothing-to-move" });
  expect(server).not.toHaveBeenCalled();
});

function serverAnswers(response: Response) {
  const server = vi.fn<typeof fetch>(async () => response.clone());
  vi.stubGlobal("fetch", server);

  return server;
}

function emptyStorage() {
  const items = new Map<string, string>();

  return {
    getItem: (key: string) => items.get(key) ?? null,
    setItem: (key: string, value: string) => void items.set(key, value),
    removeItem: (key: string) => void items.delete(key),
  };
}
