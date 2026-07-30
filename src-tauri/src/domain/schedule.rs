//! MVP schedule definitions and their effective-dated revisions.

use crate::{
    identity::{HabitId, ScheduleRevisionId},
    temporal::{EffectiveDateRange, TimeZoneId, UtcInstant, Weekday},
};
use std::{error::Error, fmt};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ScheduleError {
    EmptySelectedWeekdays,
    InvalidMonthlyDay(u8),
    InvalidWeeklyQuota(u8),
}

impl fmt::Display for ScheduleError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptySelectedWeekdays => {
                formatter.write_str("selected-weekday schedule requires at least one weekday")
            }
            Self::InvalidMonthlyDay(day) => {
                write!(
                    formatter,
                    "monthly target day {day} must be between 1 and 31"
                )
            }
            Self::InvalidWeeklyQuota(quota) => write!(
                formatter,
                "X-per-week quota {quota} must be between 1 and 7 distinct local dates"
            ),
        }
    }
}

impl Error for ScheduleError {}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct WeekdaySet(u8);

impl WeekdaySet {
    pub fn new(days: impl IntoIterator<Item = Weekday>) -> Result<Self, ScheduleError> {
        let mask = days
            .into_iter()
            .fold(0_u8, |mask, day| mask | weekday_bit(day));
        if mask == 0 {
            return Err(ScheduleError::EmptySelectedWeekdays);
        }
        Ok(Self(mask))
    }

    pub fn contains(self, day: Weekday) -> bool {
        self.0 & weekday_bit(day) != 0
    }

    pub const fn bitmask(self) -> u8 {
        self.0
    }
}

const fn weekday_bit(day: Weekday) -> u8 {
    match day {
        Weekday::Monday => 1 << 0,
        Weekday::Tuesday => 1 << 1,
        Weekday::Wednesday => 1 << 2,
        Weekday::Thursday => 1 << 3,
        Weekday::Friday => 1 << 4,
        Weekday::Saturday => 1 << 5,
        Weekday::Sunday => 1 << 6,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MonthDay(u8);

impl MonthDay {
    pub fn new(day: u8) -> Result<Self, ScheduleError> {
        if !(1..=31).contains(&day) {
            return Err(ScheduleError::InvalidMonthlyDay(day));
        }
        Ok(Self(day))
    }

    pub const fn value(self) -> u8 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WeeklyQuota(u8);

impl WeeklyQuota {
    pub fn new(quota: u8) -> Result<Self, ScheduleError> {
        if !(1..=7).contains(&quota) {
            return Err(ScheduleError::InvalidWeeklyQuota(quota));
        }
        Ok(Self(quota))
    }

    pub const fn value(self) -> u8 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Schedule {
    Daily,
    Weekly,
    Monthly { target_day: MonthDay },
    TimesPerWeek { quota: WeeklyQuota },
    SelectedWeekdays { weekdays: WeekdaySet },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScheduleRevision {
    id: ScheduleRevisionId,
    habit_id: HabitId,
    schedule: Schedule,
    timezone: TimeZoneId,
    week_start: Weekday,
    effective_range: EffectiveDateRange,
    recorded_at: UtcInstant,
}

impl ScheduleRevision {
    pub fn new(
        id: ScheduleRevisionId,
        habit_id: HabitId,
        schedule: Schedule,
        timezone: TimeZoneId,
        week_start: Weekday,
        effective_range: EffectiveDateRange,
        recorded_at: UtcInstant,
    ) -> Self {
        Self {
            id,
            habit_id,
            schedule,
            timezone,
            week_start,
            effective_range,
            recorded_at,
        }
    }

    pub const fn id(&self) -> ScheduleRevisionId {
        self.id
    }

    pub const fn habit_id(&self) -> HabitId {
        self.habit_id
    }

    pub const fn schedule(&self) -> Schedule {
        self.schedule
    }

    pub fn timezone(&self) -> &TimeZoneId {
        &self.timezone
    }

    pub const fn week_start(&self) -> Weekday {
        self.week_start
    }

    pub const fn effective_range(&self) -> EffectiveDateRange {
        self.effective_range
    }

    pub const fn recorded_at(&self) -> UtcInstant {
        self.recorded_at
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schedule_values_reject_impossible_mvp_shapes() {
        assert_eq!(
            WeekdaySet::new([]),
            Err(ScheduleError::EmptySelectedWeekdays)
        );
        assert_eq!(MonthDay::new(0), Err(ScheduleError::InvalidMonthlyDay(0)));
        assert_eq!(
            WeeklyQuota::new(8),
            Err(ScheduleError::InvalidWeeklyQuota(8))
        );
    }
}
