import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { getSeasons } from "../../src/features/gardens/get-seasons";

const GROWING_SEASON = { start: "05-15", end: "10-01" };
const SEASONS = [
  { startsOn: "2026-05-15", endsOn: "2026-10-01" },
  { startsOn: "2027-05-15", endsOn: "2027-10-01" },
];
const BROWSER_GARDEN = {
  browserId: "backyard",
  name: "Backyard",
  growingSeason: GROWING_SEASON,
  seasons: SEASONS,
};
const ACCOUNT_GARDEN = { id: 7, ...BROWSER_GARDEN };

const NEXT = { startsOn: "2028-05-15", endsOn: "2028-10-01" };

const ANSWER = { seasons: SEASONS, next: NEXT, today: "2027-07-15" };
const LOADED = { status: "loaded", ...ANSWER };

const KIRITIMATI = { name: "Pacific/Kiritimati", minutesFromUtc: "840" };

beforeEach(() => {
  vi.stubEnv("TZ", KIRITIMATI.name);
});

afterEach(() => {
  vi.unstubAllGlobals();
  vi.unstubAllEnvs();
});

test("account garden gets its seasons and the gardener's date", async () => {
  const server = serverAnswers(Response.json(ANSWER));

  expect(await getSeasons(ACCOUNT_GARDEN)).toMatchObject(LOADED);

  const [address, request] = server.mock.calls[0];
  expect(address).toBe("/api/gardens/7/seasons");
  expect(timeZoneSent(request)).toBe(KIRITIMATI.minutesFromUtc);
});

test("browser garden gets the same", async () => {
  const server = serverAnswers(Response.json(ANSWER));

  expect(await getSeasons(BROWSER_GARDEN)).toMatchObject(LOADED);

  const [address, request] = server.mock.calls[0];
  expect(address).toBe("/api/get-seasons-browser");
  expect(timeZoneSent(request)).toBe(KIRITIMATI.minutesFromUtc);
  expect(JSON.parse(String(request?.body))).toMatchObject({
    growingSeason: GROWING_SEASON,
    seasons: SEASONS,
  });
});

test("browser garden includes seasons added since the page opened", async () => {
  const latest = { ...BROWSER_GARDEN, seasons: [...SEASONS, NEXT] };
  vi.stubGlobal("localStorage", { getItem: () => JSON.stringify(latest) });
  const server = serverAnswers(Response.json(ANSWER));

  await getSeasons(BROWSER_GARDEN);

  const [, request] = server.mock.calls[0];
  expect(JSON.parse(String(request?.body))).toMatchObject({ seasons: latest.seasons });
});

test("no season is offered when the server has none to add", async () => {
  serverAnswers(Response.json({ ...ANSWER, next: null }));

  expect(await getSeasons(ACCOUNT_GARDEN)).toEqual({ ...LOADED, next: null });
});

test("failed load says what went wrong", async () => {
  const failures = [
    { answer: new Response(null, { status: 401 }), status: "signed-out" },
    { answer: new Response(null, { status: 404 }), status: "deleted" },
    { answer: new Response(null, { status: 429 }), status: "unavailable" },
    { answer: new Response(null, { status: 500 }), status: "unavailable" },
    { answer: new Response("<html>"), status: "unavailable" },
    { answer: Response.json({ ...ANSWER, seasons: [] }), status: "unavailable" },
    { answer: Response.json({ ...ANSWER, next: undefined }), status: "unavailable" },
    { answer: Response.json({ ...ANSWER, today: undefined }), status: "unavailable" },
  ];

  for (const { answer, status } of failures) {
    serverAnswers(answer);
    expect(await getSeasons(ACCOUNT_GARDEN)).toEqual({ status });
  }

  vi.stubGlobal("fetch", vi.fn().mockRejectedValue(new TypeError("offline")));
  expect(await getSeasons(ACCOUNT_GARDEN)).toEqual({ status: "unavailable" });
  expect(await getSeasons(BROWSER_GARDEN)).toEqual({ status: "unavailable" });
});

function serverAnswers(response: Response) {
  const server = vi.fn<typeof fetch>(async () => response.clone());
  vi.stubGlobal("fetch", server);

  return server;
}

function timeZoneSent(request?: RequestInit) {
  return new Headers(request?.headers).get("Minutes-From-UTC");
}
