export function retryTime(response: Response): number | null {
  const waitSeconds = Number(response.headers.get("Retry-After"));

  return waitSeconds > 0 ? Date.now() + waitSeconds * 1000 : null;
}
