const VERSION_ADDRESS = "/api/version";

export type Version = { status: "available"; number: string } | { status: "unavailable" };

export async function getVersion(): Promise<Version> {
  try {
    const response = await fetch(VERSION_ADDRESS);
    if (!response.ok) return { status: "unavailable" };

    return { status: "available", number: await response.text() };
  } catch {
    return { status: "unavailable" };
  }
}
