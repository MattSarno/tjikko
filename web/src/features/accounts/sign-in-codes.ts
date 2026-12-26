import { postJson } from "./post-json";
import { retryTime } from "./retry-time";

const SIGN_IN_CODES_ADDRESS = "/api/sign-in-codes";

export type SentCode =
  | { status: "sent"; codeLength: number }
  | { status: "too-many-codes"; retryAt: number | null }
  | { status: "unavailable" };

export async function sendCode(email: string): Promise<SentCode> {
  const posted = await postJson(SIGN_IN_CODES_ADDRESS, { email });

  if (posted.status === "unavailable") return { status: "unavailable" };
  if (posted.response.status === 429) {
    return { status: "too-many-codes", retryAt: retryTime(posted.response) };
  }
  if (!posted.response.ok) return { status: "unavailable" };

  try {
    const { codeLength } = await posted.response.json();
    return { status: "sent", codeLength };
  } catch {
    return { status: "unavailable" };
  }
}
