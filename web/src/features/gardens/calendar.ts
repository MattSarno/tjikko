const MONTHS = [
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

export function readableDate(date: string): string {
  const [year, month, day] = date.split("-").map(Number);

  return `${MONTHS[month - 1]} ${day}, ${year}`;
}

export function readableMonthDay(monthDay: string): string {
  const [month, day] = monthDay.split("-").map(Number);

  return `${MONTHS[month - 1]} ${day}`;
}
