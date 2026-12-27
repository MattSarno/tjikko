import { daysInMonth, monthDay } from "./calendar";

export function pickableDays(month: number, otherDate: string | null): number[] {
  const days: number[] = [];

  for (let day = 1; day <= daysInMonth(month); day++) {
    if (monthDay(month, day) !== otherDate) days.push(day);
  }

  return days;
}
