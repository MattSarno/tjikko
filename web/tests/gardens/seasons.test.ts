import { expect, test } from "vitest";
import {
  isOnCalendar,
  seasonStatus,
  seasonToShow,
  seasonYears,
} from "../../src/features/gardens/seasons";

const SEASON_2026 = { startsOn: "2026-05-15", endsOn: "2026-10-01" };
const SEASON_2027 = { startsOn: "2027-05-15", endsOn: "2027-10-01" };
const SEASON_2028 = { startsOn: "2028-05-15", endsOn: "2028-10-01" };
const OVER_NEW_YEAR = { startsOn: "2027-10-01", endsOn: "2028-04-05" };

test("season is growing from its first day through its last", () => {
  expect(seasonStatus(SEASON_2027, "2027-05-14")).toBe("coming-up");
  expect(seasonStatus(SEASON_2027, "2027-05-15")).toBe("growing-now");
  expect(seasonStatus(SEASON_2027, "2027-10-01")).toBe("growing-now");
  expect(seasonStatus(SEASON_2027, "2027-10-02")).toBe("finished");
});

test("garden opens on the proper season", () => {
  const seasons = [SEASON_2026, SEASON_2027, SEASON_2028];

  const growingNow = seasonToShow(seasons, "2027-07-15");
  expect(growingNow).toEqual(SEASON_2027);

  const comingUpNext = seasonToShow(seasons, "2027-01-01");
  expect(comingUpNext).toEqual(SEASON_2027);

  const latestFinished = seasonToShow(seasons, "2029-07-15");
  expect(latestFinished).toEqual(SEASON_2028);
});

test("today shows on its own year's calendar, in season or not", () => {
  expect(isOnCalendar("2027-01-01", SEASON_2027)).toBe(true);
  expect(isOnCalendar("2027-12-31", SEASON_2027)).toBe(true);
  expect(isOnCalendar("2027-01-01", SEASON_2026)).toBe(false);
  expect(isOnCalendar("2027-01-01", SEASON_2028)).toBe(false);

  const januaryBefore = "2027-01-01";
  const januaryInSeason = "2028-01-01";
  const decemberAfter = "2028-12-31";
  expect(isOnCalendar(januaryBefore, OVER_NEW_YEAR)).toBe(false);
  expect(isOnCalendar(januaryInSeason, OVER_NEW_YEAR)).toBe(true);
  expect(isOnCalendar(decemberAfter, OVER_NEW_YEAR)).toBe(false);
});

test("season over new year belongs to both years", () => {
  expect(seasonYears(SEASON_2027)).toEqual([2027]);
  expect(seasonYears(OVER_NEW_YEAR)).toEqual([2027, 2028]);
});
