import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { deleteGarden } from "../../src/features/gardens/delete-garden";
import { savedGarden, saveGarden } from "../../src/features/gardens/saved-garden";

const BACKYARD = {
  browserId: "backyard",
  name: "Backyard",
  growingSeason: { start: "05-15", end: "10-01" },
  seasons: [{ startsOn: "2027-05-15", endsOn: "2027-10-01" }],
};
const LOOKALIKE = { ...BACKYARD, browserId: "lookalike" };
const PATIO = { ...BACKYARD, browserId: "patio", name: "Patio" };
const ACCOUNT_BACKYARD = {
  id: 7,
  ...BACKYARD,
  seasons: [...BACKYARD.seasons, { startsOn: "2028-05-15", endsOn: "2028-10-01" }],
};

const SIGNED_IN = { mayBeSignedIn: true };
const NEVER_SIGNED_IN = { mayBeSignedIn: false };

beforeEach(() => {
  vi.stubGlobal("localStorage", emptyStorage());
});

afterEach(() => {
  vi.unstubAllGlobals();
});

test("account's garden is deleted and a different browser garden stays", async () => {
  for (const other of [PATIO, LOOKALIKE]) {
    saveGarden(other);
    const server = serverAnswers(204);

    const deleted = await deleteGarden(ACCOUNT_BACKYARD, "Backyard", SIGNED_IN);
    expect(deleted).toEqual({ status: "deleted" });
    expect(server).toHaveBeenCalledExactlyOnceWith("/api/gardens/7", { method: "DELETE" });
    expect(savedGarden()).toEqual({ status: "found", garden: other });
  }
});

test("leftover browser copy goes with the account's garden", async () => {
  saveGarden(BACKYARD);
  serverAnswers(204);

  await deleteGarden(ACCOUNT_BACKYARD, "Backyard", SIGNED_IN);

  expect(savedGarden()).toEqual({ status: "none" });
});

test("nothing is deleted unless the server deletes it", async () => {
  saveGarden(BACKYARD);

  for (const [answer, status] of [
    [200, "unavailable"],
    [401, "signed-out"],
    [429, "unavailable"],
    [500, "unavailable"],
  ] as const) {
    serverAnswers(answer);

    expect(await deleteGarden(ACCOUNT_BACKYARD, "Backyard", SIGNED_IN)).toEqual({ status });
    expect(savedGarden(), status).toEqual({ status: "found", garden: BACKYARD });
  }

  vi.stubGlobal("fetch", vi.fn().mockRejectedValue(new TypeError("offline")));

  const offline = await deleteGarden(ACCOUNT_BACKYARD, "Backyard", SIGNED_IN);
  expect(offline).toEqual({ status: "unavailable" });
  expect(savedGarden(), "offline").toEqual({ status: "found", garden: BACKYARD });
});

test("never signed-in gardener can delete without the server", async () => {
  saveGarden(BACKYARD);
  const server = serverAnswers(500);

  expect(await deleteGarden(BACKYARD, "Backyard", NEVER_SIGNED_IN)).toEqual({ status: "deleted" });
  expect(savedGarden()).toEqual({ status: "none" });
  expect(server).not.toHaveBeenCalled();
});

test("old tab cannot delete a newer browser garden", async () => {
  for (const newer of [PATIO, BACKYARD]) {
    saveGarden(newer);

    const deleted = await deleteGarden(LOOKALIKE, "Backyard", NEVER_SIGNED_IN);
    expect(deleted).toEqual({ status: "deleted" });
    expect(savedGarden()).toEqual({ status: "found", garden: newer });
  }
});

test("nothing is deleted when the typed name is wrong", async () => {
  const porch = { ...BACKYARD, name: "Front Porch 🍅" };
  saveGarden(porch);
  const server = serverAnswers(204);

  for (const typed of ["", " ", "Front", "Front Porch", "FrontPorch 🍅", "Back Porch 🍅"]) {
    for (const garden of [porch, { id: 7, ...porch }]) {
      expect(await deleteGarden(garden, typed, SIGNED_IN), typed).toEqual({ status: "wrong-name" });
    }
  }

  expect(server).not.toHaveBeenCalled();
  expect(savedGarden()).toEqual({ status: "found", garden: porch });
});

test("typed name matches when it looks the same", async () => {
  for (const [name, typed] of [
    ["Front Porch 🍅", "  front PORCH 🍅 "],
    ["Front  Porch", "Front Porch"],
    ["Mom’s “Garden”", `Mom's "Garden"`],
    ["Jard\u00edn", "Jardi\u0301n"],
  ]) {
    const garden = { ...BACKYARD, name };
    saveGarden(garden);

    const deleted = await deleteGarden(garden, typed, NEVER_SIGNED_IN);
    expect(deleted, name).toEqual({ status: "deleted" });
  }
});

test("browser garden that is also in the account is deleted from both", async () => {
  saveGarden(BACKYARD);
  const server = accountHolds([ACCOUNT_BACKYARD]);

  expect(await deleteGarden(BACKYARD, "Backyard", SIGNED_IN)).toEqual({ status: "deleted" });
  expect(server).toHaveBeenCalledWith("/api/gardens/7", { method: "DELETE" });
  expect(savedGarden()).toEqual({ status: "none" });
});

test("deleting a browser garden leaves the account's other garden alone", async () => {
  saveGarden(BACKYARD);
  const server = accountHolds([{ id: 8, ...LOOKALIKE }]);

  expect(await deleteGarden(BACKYARD, "Backyard", SIGNED_IN)).toEqual({ status: "deleted" });
  expect(server).not.toHaveBeenCalledWith(expect.anything(), { method: "DELETE" });
  expect(savedGarden()).toEqual({ status: "none" });
});

test("browser garden stays when the account can't be checked", async () => {
  saveGarden(BACKYARD);
  serverAnswers(500);

  expect(await deleteGarden(BACKYARD, "Backyard", SIGNED_IN)).toEqual({ status: "unavailable" });
  expect(savedGarden()).toEqual({ status: "found", garden: BACKYARD });
});

test("browser garden can be deleted after sign-in ends", async () => {
  saveGarden(BACKYARD);
  serverAnswers(401);

  expect(await deleteGarden(BACKYARD, "Backyard", SIGNED_IN)).toEqual({ status: "deleted" });
  expect(savedGarden()).toEqual({ status: "none" });
});

function serverAnswers(status: number) {
  const server = vi.fn<typeof fetch>(async () => new Response(null, { status }));
  vi.stubGlobal("fetch", server);

  return server;
}

function accountHolds(gardens: object[]) {
  const server = vi.fn<typeof fetch>(async (_, request) =>
    request?.method === "DELETE" ? new Response(null, { status: 204 }) : Response.json(gardens),
  );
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
