import { SESSION_ADDRESS } from "./session";

export type SignOut = { status: "signed-out" } | { status: "unavailable" };

export async function signOut(): Promise<SignOut> {
  try {
    const response = await fetch(SESSION_ADDRESS, { method: "DELETE" });

    return { status: response.ok ? "signed-out" : "unavailable" };
  } catch {
    return { status: "unavailable" };
  }
}
