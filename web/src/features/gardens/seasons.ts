import { monthDayOf } from "./calendar";

export type Season = { startsOn: string; endsOn: string };

export type SeasonStatus = "finished" | "growing-now" | "coming-up";

export function seasonStatus({ startsOn, endsOn }: Season, today: string): SeasonStatus {
  if (today < startsOn) return "coming-up";
  if (today > endsOn) return "finished";

  return "growing-now";
}

export function seasonToShow(seasons: Season[], today: string): Season {
  const currentOrNext = seasons.find((season) => seasonStatus(season, today) !== "finished");
  const latest = seasons[seasons.length - 1];

  return currentOrNext ?? latest;
}

export function seasonYears({ startsOn, endsOn }: Season): number[] {
  const firstYear = yearOf(startsOn);
  const lastYear = yearOf(endsOn);

  return firstYear === lastYear ? [firstYear] : [firstYear, lastYear];
}

export function isOnCalendar(today: string, season: Season): boolean {
  const [firstYear, secondYear] = seasonYears(season);
  if (secondYear === undefined) return yearOf(today) === firstYear;

  const seasonBeforeEnded = `${firstYear}-${monthDayOf(season.endsOn)}`;
  const seasonAfterStarts = `${secondYear}-${monthDayOf(season.startsOn)}`;

  return today > seasonBeforeEnded && today < seasonAfterStarts;
}

export function isSeason(value: unknown): value is Season {
  return (
    typeof value === "object" &&
    value !== null &&
    "startsOn" in value &&
    typeof value.startsOn === "string" &&
    "endsOn" in value &&
    typeof value.endsOn === "string"
  );
}

function yearOf(date: string): number {
  const [year] = date.split("-");

  return Number(year);
}
