const STORAGE_KEY = "just-signed-in";

export function rememberJustSignedIn() {
  try {
    sessionStorage.setItem(STORAGE_KEY, "yes");
  } catch {
    return;
  }
}

export function takeJustSignedIn(): boolean {
  try {
    const justSignedIn = sessionStorage.getItem(STORAGE_KEY) !== null;
    sessionStorage.removeItem(STORAGE_KEY);

    return justSignedIn;
  } catch {
    return false;
  }
}
