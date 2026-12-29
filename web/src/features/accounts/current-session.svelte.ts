import { mayBeSignedIn } from "./may-be-signed-in";
import { getSession } from "./session";

let mayHaveSession = $state(mayBeSignedIn());
let session = $state(getSession());

export function currentSession() {
  return session;
}

export function mayHaveCurrentSession() {
  return mayHaveSession;
}

export function refreshSession() {
  mayHaveSession = mayBeSignedIn();
  session = getSession();
}
