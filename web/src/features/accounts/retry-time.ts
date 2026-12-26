export function retryTime(response: Response): number | null {
  const waitSeconds = Number(response.headers.get("Retry-After"));
  if (!(waitSeconds > 0)) return null;

  return Date.now() + waitSeconds * 1000;
}
