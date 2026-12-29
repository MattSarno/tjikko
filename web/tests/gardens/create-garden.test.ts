import { afterEach, beforeEach, expect, test, vi } from "vitest";

const NOON = new Date("2026-12-27T12:00:00Z");
const NEW_GARDEN = { name: "Backyard", growingSeason: { start: "05-15", end: "10-01" } };
const GARDEN = { ...NEW_GARDEN, seasons: [{ start: "2027-05-15", end: "2027-10-01" }] };
const ACCOUNT_GARDEN = { id: 1, ...GARDEN };

beforeEach(() => {
  vi.stubGlobal("localStorage", emptyStorage());
});

afterEach(() => {
  vi.unstubAllGlobals();
  vi.unstubAllEnvs();
});

test("garden is still there after a reload", async () => {
  serverAnswers(Response.json(GARDEN));

  const { createGarden } = await openPage();
  expect(await createGarden(NEW_GARDEN, NOON)).toEqual({ status: "created", garden: GARDEN });

  const { savedGarden } = await openPage();
  expect(savedGarden()).toEqual({ status: "found", garden: GARDEN });
});

test("app opens on the saved garden, or offers to create one", async () => {
  vi.stubGlobal("location", { pathname: "/" });
  serverAnswers(Response.json(GARDEN));

  const firstVisit = await openApp();
  expect(firstVisit).toContain("Create a garden");

  const { createGarden } = await openPage();
  await createGarden(NEW_GARDEN, NOON);

  const nextVisit = await openApp();
  expect(nextVisit).toContain("Backyard");
  expect(nextVisit).not.toContain("Create a garden");
});

test("new garden is sent to the server", async () => {
  const server = serverAnswers(Response.json(GARDEN));

  const { createGarden } = await openPage();
  await createGarden(NEW_GARDEN, NOON);

  const [address, request] = server.mock.calls[0];
  expect(address).toBe("/api/gardens");
  expect(request?.method).toBe("POST");
  expect(sentTo(server)).toMatchObject(NEW_GARDEN);
});

test("refused garden says what is wrong", async () => {
  serverAnswers(Response.json({ problem: "name-too-long" }, { status: 400 }));

  const { createGarden } = await openPage();
  const result = await createGarden(NEW_GARDEN, NOON);

  expect(result).toEqual({ status: "refused", problem: "name-too-long" });
});

test("gardener is told when their account has no room for another garden", async () => {
  serverAnswers(Response.json({ problem: "account-full" }, { status: 409 }));

  const { createGarden, savedGarden } = await openPage();

  expect(await createGarden(NEW_GARDEN, NOON)).toEqual({ status: "account-full" });
  expect(savedGarden()).toEqual({ status: "none" });
});

test("garden is only saved once the server accepts it", async () => {
  const { createGarden, savedGarden } = await openPage();
  const failures = {
    refused: Response.json({ problem: "name-missing" }, { status: 400 }),
    limited: new Response(null, { status: 429, headers: { "Retry-After": "30" } }),
    unavailable: new Response(null, { status: 500 }),
  };

  for (const [status, response] of Object.entries(failures)) {
    serverAnswers(response);

    expect(await createGarden(NEW_GARDEN, NOON)).toMatchObject({ status });
    expect(savedGarden(), status).toEqual({ status: "none" });
  }

  vi.stubGlobal("fetch", vi.fn().mockRejectedValue(new TypeError("offline")));

  expect(await createGarden(NEW_GARDEN, NOON)).toMatchObject({ status: "unavailable" });
  expect(savedGarden(), "offline").toEqual({ status: "none" });
});

test("saved garden is never replaced by a new one", async () => {
  const { createGarden, savedGarden } = await openPage();
  serverAnswers(Response.json(GARDEN));
  await createGarden(NEW_GARDEN, NOON);

  serverAnswers(Response.json({ ...GARDEN, name: "Patio" }));
  const result = await createGarden({ ...NEW_GARDEN, name: "Patio" }, NOON);

  expect(savedGarden()).toEqual({ status: "found", garden: GARDEN });
  expect(result).toEqual({ status: "already-saved", garden: GARDEN });
});

test("garden saved to an account leaves no copy in the browser", async () => {
  serverAnswers(Response.json(ACCOUNT_GARDEN));

  const { createGarden, savedGarden } = await openPage();
  const result = await createGarden(NEW_GARDEN, NOON);

  expect(result).toEqual({ status: "created", garden: ACCOUNT_GARDEN });
  expect(savedGarden()).toEqual({ status: "none" });
});

test("garden saves to an account whatever the browser holds", async () => {
  const { createGarden, savedGarden } = await openPage();
  const created = { status: "created", garden: ACCOUNT_GARDEN };

  serverAnswers(Response.json({ ...GARDEN, name: "Patio" }));
  await createGarden({ ...NEW_GARDEN, name: "Patio" }, NOON);

  serverAnswers(Response.json(ACCOUNT_GARDEN));
  expect(await createGarden(NEW_GARDEN, NOON)).toEqual(created);
  expect(savedGarden()).toMatchObject({ garden: { name: "Patio" } });

  vi.stubGlobal("localStorage", blockedStorage());
  expect(await createGarden(NEW_GARDEN, NOON)).toEqual(created);
});

test("gardener is told when their browser cannot save", async () => {
  serverAnswers(Response.json(GARDEN));
  vi.stubGlobal("localStorage", blockedStorage());

  const { createGarden, savedGarden } = await openPage();

  expect(savedGarden()).toEqual({ status: "none" });
  expect(await createGarden(NEW_GARDEN, NOON)).toEqual({ status: "not-saved" });
});

test("today is the date where the gardener is", async () => {
  const places = [
    { zone: "America/Denver", now: "2027-03-10T05:00:00Z", today: "2027-03-09" },
    { zone: "Pacific/Kiritimati", now: "2027-03-09T12:00:00Z", today: "2027-03-10" },
  ];

  for (const { zone, now, today } of places) {
    vi.stubEnv("TZ", zone);
    const server = serverAnswers(Response.json(GARDEN));

    const { createGarden } = await openPage();
    await createGarden(NEW_GARDEN, new Date(now));

    expect(sentTo(server).today, zone).toBe(today);
  }
});

async function openPage() {
  vi.resetModules();
  const { createGarden } = await import("../../src/features/gardens/create-garden");
  const { savedGarden } = await import("../../src/features/gardens/saved-garden");

  return { createGarden, savedGarden };
}

async function openApp() {
  vi.resetModules();
  const { render } = await import("svelte/server");
  const { default: App } = await import("../../src/app.svelte");

  return render(App).body;
}

function serverAnswers(response: Response) {
  const server = vi.fn<typeof fetch>(async () => response.clone());
  vi.stubGlobal("fetch", server);

  return server;
}

function sentTo(server: ReturnType<typeof serverAnswers>) {
  return JSON.parse(String(server.mock.calls[0][1]?.body));
}

function emptyStorage() {
  const items = new Map<string, string>();

  return {
    getItem: (key: string) => items.get(key) ?? null,
    setItem: (key: string, value: string) => void items.set(key, value),
  };
}

function blockedStorage() {
  const refuse = () => {
    throw new DOMException("Storage is blocked", "SecurityError");
  };

  return { getItem: refuse, setItem: refuse };
}
