import { expect, test } from "vitest";
import { browserGardenProblem } from "../../src/features/gardens/browser-garden-problem";

const BACKYARD = {
  browserId: "backyard",
  name: "Backyard",
  growingSeason: { start: "05-15", end: "10-01" },
  seasons: [{ startsOn: "2027-05-15", endsOn: "2027-10-01" }],
};
const ACCOUNT_BACKYARD = {
  id: 1,
  ...BACKYARD,
  seasons: [...BACKYARD.seasons, { startsOn: "2028-05-15", endsOn: "2028-10-01" }],
};
const LOOKALIKE = { ...BACKYARD, browserId: "lookalike" };
const PATIO = { ...BACKYARD, browserId: "patio", name: "Patio" };

const LOADING = { status: "loading" } as const;
const SIGNED_OUT = { status: "signed-out" } as const;
const UNAVAILABLE = { status: "unavailable" } as const;
const EMPTY_ACCOUNT = accountWith();

const IN_BROWSER = { status: "found", garden: BACKYARD } as const;
const NOT_IN_BROWSER = { status: "none" } as const;

const SIGNED_IN = { mayBeSignedIn: true };
const NEVER_SIGNED_IN = { mayBeSignedIn: false };

test("signed-in gardener is told their garden did not save", () => {
  for (const account of [EMPTY_ACCOUNT, UNAVAILABLE]) {
    const problem = browserGardenProblem(account, IN_BROWSER, SIGNED_IN);
    expect(problem, account.status).toBe("not-saved");
  }
});

test("gardener is told when their account has no room for another garden", () => {
  for (const other of [PATIO, LOOKALIKE]) {
    const account = accountWith({ id: 1, ...other });
    expect(browserGardenProblem(account, IN_BROWSER, SIGNED_IN)).toBe("account-full");
  }
});

test("garden the account already has is not a problem", () => {
  const account = accountWith(ACCOUNT_BACKYARD);

  expect(browserGardenProblem(account, IN_BROWSER, SIGNED_IN)).toBeNull();
});

test("nothing is wrong while signed out or still loading", () => {
  expect(browserGardenProblem(SIGNED_OUT, IN_BROWSER, NEVER_SIGNED_IN)).toBeNull();
  expect(browserGardenProblem(UNAVAILABLE, IN_BROWSER, NEVER_SIGNED_IN)).toBeNull();
  expect(browserGardenProblem(LOADING, IN_BROWSER, SIGNED_IN)).toBeNull();
});

test("nothing is wrong without a garden in the browser", () => {
  for (const account of [EMPTY_ACCOUNT, UNAVAILABLE, accountWith({ id: 1, ...PATIO })]) {
    const problem = browserGardenProblem(account, NOT_IN_BROWSER, SIGNED_IN);
    expect(problem, account.status).toBeNull();
  }
});

function accountWith(...gardens: (typeof BACKYARD & { id: number })[]) {
  return { status: "loaded" as const, gardens };
}
