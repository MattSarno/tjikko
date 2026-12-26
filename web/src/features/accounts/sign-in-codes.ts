import { postJson } from "./post-json";

const SIGN_IN_CODES_ADDRESS = "/api/sign-in-codes";

export type SentCode = { status: "sent"; codeLength: number } | { status: "unavailable" };

export async function sendCode(email: string): Promise<SentCode> {
  try {
    const response = await postJson(SIGN_IN_CODES_ADDRESS, { email });

    if (!response.ok) return { status: "unavailable" };

    const { codeLength } = await response.json();
    return { status: "sent", codeLength };
  } catch {
    return { status: "unavailable" };
  }
}
