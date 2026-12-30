export type Posted = { status: "responded"; response: Response } | { status: "unavailable" };

export async function postJson(
  address: string,
  body: object,
  extraHeaders: Record<string, string> = {},
): Promise<Posted> {
  try {
    const response = await fetch(address, {
      method: "POST",
      headers: { "Content-Type": "application/json", ...extraHeaders },
      body: JSON.stringify(body),
    });

    return { status: "responded", response };
  } catch {
    return { status: "unavailable" };
  }
}
