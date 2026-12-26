import { postJson } from "./post-json";

const SIGN_IN_CODES_ADDRESS = "/api/sign-in-codes";

export type SentCode = { status: "sent" } | { status: "unavailable" };

export async function sendCode(email: string): Promise<SentCode> {
  try {
    const response = await postJson(SIGN_IN_CODES_ADDRESS, { email });

    return { status: response.ok ? "sent" : "unavailable" };
  } catch {
    return { status: "unavailable" };
  }
}
