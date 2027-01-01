import { isGarden, isSameGarden, type Garden } from "./garden";

const STORAGE_KEY = "garden";

export type SavedGarden = { status: "found"; garden: Garden } | { status: "none" };

export type SaveResult = { status: "saved" } | { status: "not-saved" };

export function savedGarden(): SavedGarden {
  try {
    const saved: unknown = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? "null");
    if (!isGarden(saved)) return { status: "none" };

    return { status: "found", garden: saved };
  } catch {
    return { status: "none" };
  }
}

export function browserCopy(garden: Garden): Garden | null {
  const browser = savedGarden();
  if (browser.status === "none" || !isSameGarden(browser.garden, garden)) return null;

  return browser.garden;
}

export function saveGarden(garden: Garden): SaveResult {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(garden));

    return { status: "saved" };
  } catch {
    return { status: "not-saved" };
  }
}

export function forgetGarden() {
  try {
    localStorage.removeItem(STORAGE_KEY);
  } catch {
    return;
  }
}
