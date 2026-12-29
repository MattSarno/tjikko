import { GARDENS_ADDRESS } from "./create-garden";
import { isGarden, type Garden } from "./garden";

export type AccountGardens =
  | { status: "loaded"; gardens: Garden[] }
  | { status: "signed-out" }
  | { status: "unavailable" };

export async function accountGardens(): Promise<AccountGardens> {
  try {
    const response = await fetch(GARDENS_ADDRESS);

    if (response.status === 401) return { status: "signed-out" };
    if (!response.ok) return { status: "unavailable" };

    const gardens: unknown = await response.json();
    if (!Array.isArray(gardens) || !gardens.every(isGarden)) return { status: "unavailable" };

    return { status: "loaded", gardens };
  } catch {
    return { status: "unavailable" };
  }
}
