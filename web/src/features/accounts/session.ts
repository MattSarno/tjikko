import { forgetSignedIn, rememberSignedIn } from "./may-be-signed-in";

export const SESSION_ADDRESS = "/api/session";

export type Session =
  | { status: "signed-in"; email: string }
  | { status: "signed-out" }
  | { status: "unavailable" };

export async function getSession(): Promise<Session> {
  try {
    const response = await fetch(SESSION_ADDRESS);

    if (response.status === 401) {
      forgetSignedIn();
      return { status: "signed-out" };
    }
    if (!response.ok) return { status: "unavailable" };

    rememberSignedIn();
    return { status: "signed-in", email: await response.text() };
  } catch {
    return { status: "unavailable" };
  }
}
