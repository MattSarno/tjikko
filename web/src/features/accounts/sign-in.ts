import { postJson } from "../http";
import { rememberJustSignedIn } from "./just-signed-in";
import { rememberSignedIn } from "./may-be-signed-in";
import { retryTime } from "./retry-time";
import { SESSION_ADDRESS } from "./session";

const BAD_CODE_REASONS = ["wrong", "expired", "too-many-tries"] as const;

export type BadCodeReason = (typeof BAD_CODE_REASONS)[number];

export type SignInResult =
  | { status: "signed-in" }
  | { status: "bad-code"; reason: BadCodeReason }
  | { status: "limited"; retryAt: number | null }
  | { status: "unavailable" };

export async function signIn(email: string, code: string): Promise<SignInResult> {
  const posted = await postJson(SESSION_ADDRESS, { email, code });

  if (posted.status === "unavailable") return { status: "unavailable" };
  if (posted.response.status === 401) return readBadCode(posted.response);
  if (posted.response.status === 429) {
    return { status: "limited", retryAt: retryTime(posted.response) };
  }
  if (!posted.response.ok) return { status: "unavailable" };

  rememberSignedIn();
  rememberJustSignedIn();
  return { status: "signed-in" };
}

async function readBadCode(response: Response): Promise<SignInResult> {
  try {
    const body: unknown = await response.json();
    if (!hasBadCodeReason(body)) return { status: "unavailable" };

    return { status: "bad-code", reason: body.reason };
  } catch {
    return { status: "unavailable" };
  }
}

function hasBadCodeReason(body: unknown): body is { reason: BadCodeReason } {
  return (
    typeof body === "object" &&
    body !== null &&
    "reason" in body &&
    BAD_CODE_REASONS.some((reason) => reason === body.reason)
  );
}
