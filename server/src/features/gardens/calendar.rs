use std::{
    error::Error,
    fmt::{self, Display, Formatter},
    ops::RangeInclusive,
};

use serde::{Serialize, Serializer};

const YEARS_ALLOWED: RangeInclusive<u32> = 2000..=9998;
const LONGEST_MONTHS: [u32; 12] = [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
const LEAP_DAY: MonthDay = MonthDay { month: 2, day: 29 };

#[derive(Clone, Copy, PartialEq, PartialOrd)]
pub struct Date {
    pub year: u32,
    pub month_day: MonthDay,
}

impl Date {
    pub fn parse_in_allowed_years(text: &str) -> Option<Self> {
        Self::parse(text).filter(|date| YEARS_ALLOWED.contains(&date.year))
    }

    pub fn parse(text: &str) -> Option<Self> {
        let (year, month_day) = text.split_once('-')?;
        let year = parse_digits(year, 4)?;
        let month_day = MonthDay::parse(month_day)?;

        if month_day == LEAP_DAY && !is_leap_year(year) {
            return None;
        }

        Some(Self { year, month_day })
    }
}

impl TryFrom<String> for Date {
    type Error = UnreadableDate;

    fn try_from(text: String) -> Result<Self, UnreadableDate> {
        Self::parse(&text).ok_or(UnreadableDate(text))
    }
}

impl Display for Date {
    fn fmt(&self, formatter: &mut Formatter) -> fmt::Result {
        write!(formatter, "{:04}-{}", self.year, self.month_day)
    }
}

impl Serialize for Date {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

#[derive(Clone, Copy, PartialEq, PartialOrd)]
pub struct MonthDay {
    month: u32,
    day: u32,
}

impl MonthDay {
    pub fn parse_yearly(text: &str) -> Option<Self> {
        Self::parse(text).filter(|month_day| *month_day != LEAP_DAY)
    }

    fn parse(text: &str) -> Option<Self> {
        let (month, day) = text.split_once('-')?;
        let month = parse_digits(month, 2)?;
        let day = parse_digits(day, 2)?;

        let month_index = month.checked_sub(1)? as usize;
        let last_day = *LONGEST_MONTHS.get(month_index)?;
        if day == 0 || day > last_day {
            return None;
        }

        Some(Self { month, day })
    }
}

impl TryFrom<String> for MonthDay {
    type Error = UnreadableDate;

    fn try_from(text: String) -> Result<Self, UnreadableDate> {
        Self::parse(&text).ok_or(UnreadableDate(text))
    }
}

impl Display for MonthDay {
    fn fmt(&self, formatter: &mut Formatter) -> fmt::Result {
        write!(formatter, "{:02}-{:02}", self.month, self.day)
    }
}

impl Serialize for MonthDay {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

#[derive(Debug)]
pub struct UnreadableDate(String);

impl Display for UnreadableDate {
    fn fmt(&self, formatter: &mut Formatter) -> fmt::Result {
        write!(formatter, "{:?} is not a date", self.0)
    }
}

impl Error for UnreadableDate {}

fn parse_digits(text: &str, length: usize) -> Option<u32> {
    if text.len() != length || !text.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }

    text.parse().ok()
}

fn is_leap_year(year: u32) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}
