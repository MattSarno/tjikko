import { afterEach, beforeEach, expect, test, vi } from "vitest";

beforeEach(() => {
  vi.stubGlobal("localStorage", emptyStorage());
  vi.stubGlobal("sessionStorage", emptyStorage());
});

afterEach(() => {
  vi.unstubAllGlobals();
});

test("signing in only counts as new once", async () => {
  serverAnswers(new Response(null, { status: 204 }));

  const signInPage = await openPage();
  await signInPage.signIn("fern@example.com", "123456");

  const homepage = await openPage();
  expect(homepage.takeJustSignedIn()).toBe(true);
  expect(homepage.takeJustSignedIn()).toBe(false);

  const nextVisit = await openPage();
  expect(nextVisit.takeJustSignedIn()).toBe(false);
});

test("coming back or getting the code wrong is not signing in", async () => {
  const { getSession, signIn, takeJustSignedIn } = await openPage();

  serverAnswers(new Response("fern@example.com"));
  await getSession();
  expect(takeJustSignedIn()).toBe(false);

  serverAnswers(Response.json({ reason: "wrong" }, { status: 401 }));
  await signIn("fern@example.com", "000000");
  expect(takeJustSignedIn()).toBe(false);
});

async function openPage() {
  vi.resetModules();
  const { getSession } = await import("../../src/features/accounts/session");
  const { signIn } = await import("../../src/features/accounts/sign-in");
  const { takeJustSignedIn } = await import("../../src/features/accounts/just-signed-in");

  return { getSession, signIn, takeJustSignedIn };
}

function serverAnswers(response: Response) {
  vi.stubGlobal("fetch", async () => response.clone());
}

function emptyStorage() {
  const items = new Map<string, string>();

  return {
    getItem: (key: string) => items.get(key) ?? null,
    setItem: (key: string, value: string) => void items.set(key, value),
    removeItem: (key: string) => void items.delete(key),
  };
}
