export const MONTHS = [
  "January",
  "February",
  "March",
  "April",
  "May",
  "June",
  "July",
  "August",
  "September",
  "October",
  "November",
  "December",
];

const YEAR_WITHOUT_LEAP_DAY = 2027;

export function monthDay(month: number, day: number): string {
  return `${String(month).padStart(2, "0")}-${String(day).padStart(2, "0")}`;
}

export function monthDayOf(date: string): string {
  return date.slice("YYYY-".length);
}

export function daysInMonth(month: number): number {
  return new Date(YEAR_WITHOUT_LEAP_DAY, month, 0).getDate();
}

export function readableDate(date: string): string {
  const [year, month, day] = date.split("-").map(Number);

  return `${MONTHS[month - 1]} ${day}, ${year}`;
}

export function readableYears([firstYear, ...laterYears]: number[]): string {
  const endings = laterYears.map((year) => `–${String(year).slice(-2)}`);

  return `${firstYear}${endings.join("")}`;
}

export function readableMonthDay(monthDay: string): string {
  const [month, day] = monthDay.split("-").map(Number);

  return `${MONTHS[month - 1]} ${day}`;
}
