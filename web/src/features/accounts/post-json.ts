export type Posted = { status: "responded"; response: Response } | { status: "unavailable" };

export async function postJson(address: string, body: object): Promise<Posted> {
  try {
    const response = await fetch(address, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(body),
    });

    return { status: "responded", response };
  } catch {
    return { status: "unavailable" };
  }
}
