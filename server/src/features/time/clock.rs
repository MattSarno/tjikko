use std::time::SystemTime;

use super::calendar::Date;

const MINUTES_IN_A_DAY: u64 = 24 * 60;

#[derive(Clone, Copy)]
pub enum Clock {
    Real,
    StoppedAt { minutes_since_1970: u64 },
}

impl Clock {
    pub fn stopped_at(date: &str, hour: u64) -> Option<Self> {
        let days = Date::parse(date)?.days_since_1970();

        Some(Self::StoppedAt {
            minutes_since_1970: days * MINUTES_IN_A_DAY + hour * 60,
        })
    }

    pub fn today(self, minutes_from_utc: i64) -> Date {
        let minutes = match self {
            Self::Real => {
                let since_1970 = SystemTime::UNIX_EPOCH.elapsed().unwrap_or_default();
                since_1970.as_secs() / 60
            }
            Self::StoppedAt { minutes_since_1970 } => minutes_since_1970,
        };
        let local_minutes = minutes.saturating_add_signed(minutes_from_utc);

        Date::from_days_since_1970(local_minutes / MINUTES_IN_A_DAY)
    }
}
