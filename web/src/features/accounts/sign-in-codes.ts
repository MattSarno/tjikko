import { postJson } from "./post-json";
import { retryTime } from "./retry-time";

const SIGN_IN_CODES_ADDRESS = "/api/sign-in-codes";

export type SentCode = { status: "sent"; codeLength: number; retryAt: number | null };

export type SendCodeResult =
  | SentCode
  | { status: "impossible-email"; retryAt: null }
  | { status: "too-many-codes"; retryAt: number | null }
  | { status: "unavailable"; retryAt: number | null };

export async function sendCode(email: string): Promise<SendCodeResult> {
  const posted = await postJson(SIGN_IN_CODES_ADDRESS, { email });

  if (posted.status === "unavailable") return { status: "unavailable", retryAt: null };

  if (posted.response.status === 400) return { status: "impossible-email", retryAt: null };

  const retryAt = retryTime(posted.response);
  if (posted.response.status === 429) return { status: "too-many-codes", retryAt };
  if (!posted.response.ok) return { status: "unavailable", retryAt };

  try {
    const body: unknown = await posted.response.json();
    if (!hasCodeLength(body)) return { status: "unavailable", retryAt };

    return { status: "sent", codeLength: body.codeLength, retryAt };
  } catch {
    return { status: "unavailable", retryAt };
  }
}

function hasCodeLength(body: unknown): body is { codeLength: number } {
  return (
    typeof body === "object" &&
    body !== null &&
    "codeLength" in body &&
    typeof body.codeLength === "number"
  );
}
