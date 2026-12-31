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
  const garden = {
    name: "Backyard",
    growingSeason: { start: "05-15", end: "10-01" },
    seasons: [{ startsOn: "2027-05-15", endsOn: "2027-10-01" }],
  };

  for (const zone of ["America/Denver", "Pacific/Kiritimati"]) {
    vi.stubEnv("TZ", zone);
    vi.resetModules();
    const { render } = await import("svelte/server");
    const { default: GardenPacket } = await import(
      "../../src/features/gardens/garden-packet.svelte"
    );

    const { body } = render(GardenPacket, { props: { garden } });

    expect(body, zone).toContain("May 15, 2027");
    expect(body, zone).toContain("October 1, 2027");
  }
});
