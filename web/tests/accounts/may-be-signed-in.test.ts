import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { mayBeSignedIn } from "../../src/features/accounts/may-be-signed-in";
import { getSession } from "../../src/features/accounts/session";
import { signIn } from "../../src/features/accounts/sign-in";
import { signOut } from "../../src/features/accounts/sign-out";

const items = new Map<string, string>();

beforeEach(() => {
  items.clear();
  vi.stubGlobal("localStorage", {
    getItem: (key: string) => items.get(key) ?? null,
    setItem: (key: string, value: string) => void items.set(key, value),
    removeItem: (key: string) => void items.delete(key),
  });
});

afterEach(() => {
  vi.unstubAllGlobals();
});

test("browser remembers someone is signed in until the server says otherwise", async () => {
  expect(mayBeSignedIn()).toBe(false);

  await visit(new Response("fern@example.com"));
  expect(mayBeSignedIn()).toBe(true);

  await visit(new Response(null, { status: 500 }));
  expect(mayBeSignedIn()).toBe(true);

  await visit(new Response(null, { status: 401 }));
  expect(mayBeSignedIn()).toBe(false);
});

test("signing in and out is remembered right away", async () => {
  serverAnswers(new Response(null, { status: 204 }));

  await signIn("fern@example.com", "123456");
  expect(mayBeSignedIn()).toBe(true);

  await signOut();
  expect(mayBeSignedIn()).toBe(false);
});

test("browser never keeps who is signed in", async () => {
  await visit(new Response("fern@example.com"));

  expect(mayBeSignedIn()).toBe(true);
  expect(JSON.stringify([...items])).not.toContain("fern");
});

test("blocked storage does not hide who is signed in", async () => {
  const refuse = () => {
    throw new DOMException("Storage is blocked", "SecurityError");
  };
  vi.stubGlobal("localStorage", { getItem: refuse, setItem: refuse, removeItem: refuse });
  serverAnswers(new Response("fern@example.com"));

  expect(await getSession()).toEqual({ status: "signed-in", email: "fern@example.com" });
  expect(mayBeSignedIn()).toBe(false);
});

async function visit(answer: Response) {
  serverAnswers(answer);
  await getSession();
}

function serverAnswers(response: Response) {
  vi.stubGlobal("fetch", async () => response.clone());
}
