export type SignIn = { status: "signed-in" } | { status: "bad-code" } | { status: "unavailable" };

export async function signIn(email: string, code: string): Promise<SignIn> {
  try {
    const response = await fetch("/api/session", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ email, code }),
    });

    if (response.status === 401) return { status: "bad-code" };
    if (!response.ok) return { status: "unavailable" };

    return { status: "signed-in" };
  } catch {
    return { status: "unavailable" };
  }
}
