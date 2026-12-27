import { postJson } from "./post-json";
import { retryTime } from "./retry-time";

const SIGN_IN_CODES_ADDRESS = "/api/sign-in-codes";

export type SentCode = { status: "sent"; codeLength: number; retryAt: number | null };

export type SendCode =
  | SentCode
  | { status: "too-many-codes"; retryAt: number | null }
  | { status: "unavailable" };

export async function sendCode(email: string): Promise<SendCode> {
  const posted = await postJson(SIGN_IN_CODES_ADDRESS, { email });

  if (posted.status === "unavailable") return { status: "unavailable" };
  if (posted.response.status === 429) {
    return { status: "too-many-codes", retryAt: retryTime(posted.response) };
  }
  if (!posted.response.ok) return { status: "unavailable" };

  try {
    const body: unknown = await posted.response.json();
    if (!hasCodeLength(body)) return { status: "unavailable" };

    return {
      status: "sent",
      codeLength: body.codeLength,
      retryAt: retryTime(posted.response),
    };
  } catch {
    return { status: "unavailable" };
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
