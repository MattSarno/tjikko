import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { addSeason } from "../../src/features/gardens/add-season";
import { forgetGarden, savedGarden, saveGarden } from "../../src/features/gardens/saved-garden";

const SEASON_2027 = { startsOn: "2027-05-15", endsOn: "2027-10-01" };
const SEASON_2028 = { startsOn: "2028-05-15", endsOn: "2028-10-01" };

const BROWSER_GARDEN = {
  browserId: "backyard",
  name: "Backyard",
  growingSeason: { start: "05-15", end: "10-01" },
  seasons: [SEASON_2027],
};
const ACCOUNT_GARDEN = { id: 7, ...BROWSER_GARDEN };
const PATIO = { ...BROWSER_GARDEN, browserId: "patio", name: "Patio" };

const ANSWER = { seasons: [SEASON_2027, SEASON_2028], next: null, today: "2027-07-15" };
const ADDED = { status: "added", ...ANSWER };

const KIRITIMATI = { name: "Pacific/Kiritimati", minutesFromUtc: "840" };

beforeEach(() => {
  vi.stubGlobal("localStorage", emptyStorage());
  vi.stubEnv("TZ", KIRITIMATI.name);
});

afterEach(() => {
  vi.unstubAllGlobals();
  vi.unstubAllEnvs();
});

test("season is added to the account's garden", async () => {
  const server = serverAnswers(Response.json(ANSWER));

  expect(await addSeason(ACCOUNT_GARDEN, SEASON_2028)).toEqual(ADDED);
  expect(savedGarden()).toEqual({ status: "none" });

  const [address, request] = server.mock.calls[0];
  expect(address).toBe("/api/gardens/7/seasons");
  expect(timeZoneSent(request)).toBe(KIRITIMATI.minutesFromUtc);
  expect(JSON.parse(String(request?.body))).toEqual(SEASON_2028);
});

test("browser garden keeps its new season", async () => {
  saveGarden(BROWSER_GARDEN);
  const server = serverAnswers(Response.json(ANSWER));

  expect(await addSeason(BROWSER_GARDEN, SEASON_2028)).toEqual(ADDED);
  expect(savedGarden()).toEqual({
    status: "found",
    garden: { ...BROWSER_GARDEN, seasons: [SEASON_2027, SEASON_2028] },
  });

  const [address, request] = server.mock.calls[0];
  expect(address).toBe("/api/add-season-browser");
  expect(timeZoneSent(request)).toBe(KIRITIMATI.minutesFromUtc);
  expect(JSON.parse(String(request?.body))).toMatchObject({
    growingSeason: BROWSER_GARDEN.growingSeason,
    seasons: [SEASON_2027],
    seasonToAdd: SEASON_2028,
  });
});

test("adding a season never brings back a deleted browser garden", async () => {
  saveGarden(PATIO);
  serverAnswers(Response.json(ANSWER));
  expect(await addSeason(BROWSER_GARDEN, SEASON_2028)).toEqual({ status: "deleted" });
  expect(savedGarden()).toEqual({ status: "found", garden: PATIO });

  saveGarden(BROWSER_GARDEN);
  vi.stubGlobal("fetch", async () => {
    forgetGarden();
    return Response.json(ANSWER);
  });
  expect(await addSeason(BROWSER_GARDEN, SEASON_2028)).toEqual({ status: "deleted" });
  expect(savedGarden()).toEqual({ status: "none" });
});

test("failed add says what went wrong and changes nothing", async () => {
  saveGarden(BROWSER_GARDEN);
  const failures = [
    { answer: new Response(null, { status: 401 }), status: "signed-out" },
    { answer: new Response(null, { status: 404 }), status: "deleted" },
    { answer: new Response(null, { status: 409 }), status: "unavailable" },
    { answer: new Response(null, { status: 500 }), status: "unavailable" },
    { answer: new Response("<html>"), status: "unavailable" },
  ];

  for (const { answer, status } of failures) {
    serverAnswers(answer);
    expect(await addSeason(ACCOUNT_GARDEN, SEASON_2028)).toEqual({ status });
  }

  vi.stubGlobal("fetch", vi.fn().mockRejectedValue(new TypeError("offline")));
  for (const garden of [ACCOUNT_GARDEN, BROWSER_GARDEN]) {
    expect(await addSeason(garden, SEASON_2028)).toEqual({ status: "unavailable" });
  }

  expect(savedGarden()).toEqual({ status: "found", garden: BROWSER_GARDEN });
});

test("gardener is told when their browser cannot save the season", async () => {
  saveGarden(BROWSER_GARDEN);
  serverAnswers(Response.json(ANSWER));
  vi.spyOn(localStorage, "setItem").mockImplementation(() => {
    throw new DOMException("Storage is full", "QuotaExceededError");
  });

  expect(await addSeason(BROWSER_GARDEN, SEASON_2028)).toEqual({ status: "not-saved" });
});

function serverAnswers(response: Response) {
  const server = vi.fn<typeof fetch>(async () => response.clone());
  vi.stubGlobal("fetch", server);

  return server;
}

function timeZoneSent(request?: RequestInit) {
  return new Headers(request?.headers).get("Minutes-From-UTC");
}

function emptyStorage() {
  const items = new Map<string, string>();

  return {
    getItem: (key: string) => items.get(key) ?? null,
    setItem: (key: string, value: string) => void items.set(key, value),
    removeItem: (key: string) => void items.delete(key),
  };
}
