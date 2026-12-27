import { getSession } from "./session";

let session = $state(getSession());

export function currentSession() {
  return session;
}

export function refreshSession() {
  session = getSession();
}
