import { afterEach, expect, test, vi } from "vitest";
import { accountGardens } from "../../src/features/gardens/account-gardens";
import { gardenToShow } from "../../src/features/gardens/garden-to-show";

const DATES = {
  growingSeason: { start: "05-15", end: "10-01" },
  seasons: [{ start: "2027-05-15", end: "2027-10-01" }],
};
const BACKYARD = { id: 1, name: "Backyard", ...DATES };
const PATIO = { name: "Patio", ...DATES };

const LOADING = { status: "loading" } as const;
const SIGNED_OUT = { status: "signed-out" } as const;
const UNAVAILABLE = { status: "unavailable" } as const;
const EMPTY_ACCOUNT = { status: "loaded" as const, gardens: [] };

const NOT_IN_BROWSER = { status: "none" } as const;
const PATIO_IN_BROWSER = { status: "found", garden: PATIO } as const;

afterEach(() => {
  vi.unstubAllGlobals();
});

test("account's gardens load without being kept in the browser", async () => {
  const setItem = vi.fn();
  vi.stubGlobal("localStorage", { getItem: () => null, setItem });
  const server = serverAnswers(Response.json([BACKYARD]));

  expect(await accountGardens()).toEqual({ status: "loaded", gardens: [BACKYARD] });
  expect(server).toHaveBeenCalledWith("/api/gardens");
  expect(setItem).not.toHaveBeenCalled();
});

test("failed load never looks like an empty account", async () => {
  const failures = {
    "server error": new Response(null, { status: 500 }),
    "too many requests": new Response(null, { status: 429 }),
    "not JSON": new Response("<html>"),
    "not gardens": Response.json([{ name: "Backyard" }]),
  };

  for (const [failure, response] of Object.entries(failures)) {
    serverAnswers(response);
    expect(await accountGardens(), failure).toEqual({ status: "unavailable" });
  }

  vi.stubGlobal("fetch", vi.fn().mockRejectedValue(new TypeError("offline")));
  expect(await accountGardens(), "offline").toEqual({ status: "unavailable" });

  serverAnswers(new Response(null, { status: 401 }));
  expect(await accountGardens()).toEqual({ status: "signed-out" });

  serverAnswers(Response.json([]));
  expect(await accountGardens()).toEqual({ status: "loaded", gardens: [] });
});

test("signed-out visitor can create a garden right away", () => {
  for (const account of [LOADING, UNAVAILABLE, SIGNED_OUT]) {
    const shown = gardenToShow(account, NOT_IN_BROWSER, { mayBeSignedIn: false });
    expect(shown, account.status).toEqual({ status: "none" });
  }
});

test("signed-in gardener can only create one once the server says there is none", () => {
  const signedIn = { mayBeSignedIn: true };

  expect(gardenToShow(LOADING, NOT_IN_BROWSER, signedIn)).toEqual({ status: "loading" });
  expect(gardenToShow(UNAVAILABLE, NOT_IN_BROWSER, signedIn)).toEqual({ status: "unavailable" });

  expect(gardenToShow(EMPTY_ACCOUNT, NOT_IN_BROWSER, signedIn)).toEqual({ status: "none" });
  expect(gardenToShow(SIGNED_OUT, NOT_IN_BROWSER, signedIn)).toEqual({ status: "none" });
});

test("browser's garden shows unless the account has one", () => {
  for (const account of [LOADING, UNAVAILABLE, SIGNED_OUT, EMPTY_ACCOUNT]) {
    const shown = gardenToShow(account, PATIO_IN_BROWSER, { mayBeSignedIn: true });
    expect(shown, account.status).toEqual({
      status: "found",
      savedIn: "browser",
      garden: PATIO,
    });
  }
});

test("account's garden always shows", () => {
  const account = { status: "loaded" as const, gardens: [BACKYARD] };
  const shown = { status: "found", savedIn: "account", garden: BACKYARD };

  for (const mayBeSignedIn of [true, false]) {
    expect(gardenToShow(account, NOT_IN_BROWSER, { mayBeSignedIn })).toEqual(shown);
    expect(gardenToShow(account, PATIO_IN_BROWSER, { mayBeSignedIn })).toEqual(shown);
  }
});

function serverAnswers(response: Response) {
  const server = vi.fn<typeof fetch>(async () => response.clone());
  vi.stubGlobal("fetch", server);

  return server;
}
