import { tick } from "svelte";

export const homePath = "/";

let path = $state(location.pathname);

export function currentPath(): string {
  return path;
}

export function changePagesWithoutReloading() {
  const isSupported = "navigation" in window;
  if (!isSupported) return;

  navigation.addEventListener("navigate", (event) => {
    const isReload = event.navigationType === "reload";
    const isDownload = event.downloadRequest !== null;
    if (!event.canIntercept || event.hashChange || isReload || isDownload) return;

    event.intercept({
      async handler() {
        path = new URL(event.destination.url).pathname;
        await tick();
      },
    });
  });
}
