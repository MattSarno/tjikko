import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { createGarden } from "../../src/features/gardens/create-garden";
import { moveToAccount } from "../../src/features/gardens/move-to-account";

const NEW_GARDEN = {
  browserId: "backyard",
  name: "Backyard",
  growingSeason: { start: "05-15", end: "10-01" },
};
const GARDEN = { ...NEW_GARDEN, seasons: [{ startsOn: "2027-05-15", endsOn: "2027-10-01" }] };

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
  vi.unstubAllEnvs();
});

test("server is told the gardener's time zone", async () => {
  vi.stubGlobal("localStorage", { getItem: () => JSON.stringify(GARDEN) });
  const places = [
    { zone: "America/Denver", now: "2027-01-10T12:00:00Z", minutes: "-420" },
    { zone: "America/Denver", now: "2027-07-10T12:00:00Z", minutes: "-360" },
    { zone: "Pacific/Kiritimati", now: "2027-07-10T12:00:00Z", minutes: "840" },
  ];

  for (const { zone, now, minutes } of places) {
    vi.stubEnv("TZ", zone);
    vi.setSystemTime(now);
    const server = vi.fn<typeof fetch>().mockRejectedValue(new TypeError("offline"));
    vi.stubGlobal("fetch", server);

    await createGarden(NEW_GARDEN);
    await moveToAccount();

    const sent = server.mock.calls.map(([, request]) =>
      new Headers(request?.headers).get("Minutes-From-UTC"),
    );
    expect(sent, `${zone} on ${now}`).toEqual([minutes, minutes]);
  }
});
