import { postJson } from "./post-json";
import { SESSION_ADDRESS } from "./session";

export type SignIn = { status: "signed-in" } | { status: "bad-code" } | { status: "unavailable" };

export async function signIn(email: string, code: string): Promise<SignIn> {
  try {
    const response = await postJson(SESSION_ADDRESS, { email, code });

    if (response.status === 401) return { status: "bad-code" };
    if (!response.ok) return { status: "unavailable" };

    return { status: "signed-in" };
  } catch {
    return { status: "unavailable" };
  }
}
