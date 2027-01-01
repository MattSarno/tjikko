import { afterEach, expect, test, vi } from "vitest";
import { pickableDays } from "../../src/features/gardens/pickable-days";

const MAY = 5;
const JUNE = 6;

afterEach(() => {
  vi.unstubAllEnvs();
});

test("day picked for one end is not offered for the other", () => {
  const otherDate = "05-15";

  expect(pickableDays(MAY, otherDate)).not.toContain(15);
  expect(pickableDays(MAY, otherDate)).toContain(14);
  expect(pickableDays(JUNE, otherDate)).toContain(15);
});

test("season dates are the same in every time zone", async () => {
  const inDenver = await packetIn("America/Denver");
  const inKiritimati = await packetIn("Pacific/Kiritimati");

  expect(inDenver).toBe(inKiritimati);
});

async function packetIn(zone: string) {
  const garden = {
    browserId: "backyard",
    name: "Backyard",
    growingSeason: { start: "05-15", end: "10-01" },
    seasons: [{ startsOn: "2027-05-15", endsOn: "2027-10-01" }],
  };

  vi.stubEnv("TZ", zone);
  vi.resetModules();
  const { render } = await import("svelte/server");
  const { default: GardenPacket } = await import("../../src/features/gardens/garden-packet.svelte");

  return render(GardenPacket, { props: { garden } }).body;
}
