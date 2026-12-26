export type SentCode = { status: "sent" } | { status: "unavailable" };

export async function sendCode(email: string): Promise<SentCode> {
  try {
    const response = await fetch("/api/sign-in-codes", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ email }),
    });

    return { status: response.ok ? "sent" : "unavailable" };
  } catch {
    return { status: "unavailable" };
  }
}
