import { forgetSignedIn } from "./may-be-signed-in";
import { SESSION_ADDRESS } from "./session";

export type SignOutResult = { status: "signed-out" } | { status: "unavailable" };

export async function signOut(): Promise<SignOutResult> {
  try {
    const response = await fetch(SESSION_ADDRESS, { method: "DELETE" });

    if (!response.ok) return { status: "unavailable" };

    forgetSignedIn();
    return { status: "signed-out" };
  } catch {
    return { status: "unavailable" };
  }
}
