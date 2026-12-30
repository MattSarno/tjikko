export function timeZoneHeader(): Record<string, string> {
  const minutesFromUtc = -new Date().getTimezoneOffset();

  return { "Minutes-From-UTC": String(minutesFromUtc) };
}
