const STORAGE_KEY = "may-be-signed-in";

export function mayBeSignedIn(): boolean {
  try {
    return localStorage.getItem(STORAGE_KEY) !== null;
  } catch {
    return false;
  }
}

export function rememberSignedIn() {
  try {
    localStorage.setItem(STORAGE_KEY, "yes");
  } catch {
    return;
  }
}

export function forgetSignedIn() {
  try {
    localStorage.removeItem(STORAGE_KEY);
  } catch {
    return;
  }
}

export function changedInAnotherTab(event: StorageEvent): boolean {
  const isEverythingCleared = event.key === null;

  return event.key === STORAGE_KEY || isEverythingCleared;
}
