import { postJson } from "./post-json";
import { retryTime } from "./retry-time";
import { SESSION_ADDRESS } from "./session";

export type SignIn =
  | { status: "signed-in" }
  | { status: "bad-code" }
  | { status: "too-many-tries"; retryAt: number | null }
  | { status: "unavailable" };

export async function signIn(email: string, code: string): Promise<SignIn> {
  const posted = await postJson(SESSION_ADDRESS, { email, code });

  if (posted.status === "unavailable") return { status: "unavailable" };
  if (posted.response.status === 401) return { status: "bad-code" };
  if (posted.response.status === 429) {
    return { status: "too-many-tries", retryAt: retryTime(posted.response) };
  }
  if (!posted.response.ok) return { status: "unavailable" };

  return { status: "signed-in" };
}
