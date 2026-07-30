//! Explicit temporal values for bitemporal habit history.

use chrono::{DateTime, Datelike, Days, NaiveDate, SecondsFormat, Utc};
use chrono_tz::Tz;
use std::{error::Error, fmt, str::FromStr};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TemporalError {
    InvalidRecordedInstant(String),
    InvalidEffectiveDate(String),
    InvalidTimeZone(String),
    InvalidUtcWindow,
    InvalidEffectiveRange,
    DateArithmeticOverflow,
}

impl fmt::Display for TemporalError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRecordedInstant(value) => {
                write!(formatter, "\"{value}\" is not a valid recorded instant")
            }
            Self::InvalidEffectiveDate(value) => {
                write!(formatter, "\"{value}\" is not a valid local date")
            }
            Self::InvalidTimeZone(value) => {
                write!(formatter, "\"{value}\" is not an IANA timezone identifier")
            }
            Self::InvalidUtcWindow => formatter.write_str("UTC window end must be after its start"),
            Self::InvalidEffectiveRange => {
                formatter.write_str("effective range end must be after its start")
            }
            Self::DateArithmeticOverflow => formatter.write_str("local date arithmetic overflow"),
        }
    }
}

impl Error for TemporalError {}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct UtcInstant(DateTime<Utc>);

impl UtcInstant {
    pub const fn from_datetime(value: DateTime<Utc>) -> Self {
        Self(value)
    }

    pub fn parse_rfc3339(value: &str) -> Result<Self, TemporalError> {
        DateTime::parse_from_rfc3339(value)
            .map(|instant| Self(instant.with_timezone(&Utc)))
            .map_err(|_| TemporalError::InvalidRecordedInstant(value.to_owned()))
    }

    pub const fn as_datetime(self) -> DateTime<Utc> {
        self.0
    }
}

impl fmt::Display for UtcInstant {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0.to_rfc3339_opts(SecondsFormat::Millis, true))
    }
}

impl FromStr for UtcInstant {
    type Err = TemporalError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::parse_rfc3339(value)
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct EffectiveDate(NaiveDate);

impl EffectiveDate {
    pub fn from_ymd(year: i32, month: u32, day: u32) -> Result<Self, TemporalError> {
        NaiveDate::from_ymd_opt(year, month, day)
            .map(Self)
            .ok_or_else(|| {
                TemporalError::InvalidEffectiveDate(format!("{year:04}-{month:02}-{day:02}"))
            })
    }

    pub fn parse_iso(value: &str) -> Result<Self, TemporalError> {
        NaiveDate::parse_from_str(value, "%Y-%m-%d")
            .map(Self)
            .map_err(|_| TemporalError::InvalidEffectiveDate(value.to_owned()))
    }

    pub const fn as_date(self) -> NaiveDate {
        self.0
    }

    pub const fn from_date(value: NaiveDate) -> Self {
        Self(value)
    }

    pub fn checked_add_days(self, days: u64) -> Result<Self, TemporalError> {
        self.0
            .checked_add_days(Days::new(days))
            .map(Self)
            .ok_or(TemporalError::DateArithmeticOverflow)
    }

    pub fn checked_sub_days(self, days: u64) -> Result<Self, TemporalError> {
        self.0
            .checked_sub_days(Days::new(days))
            .map(Self)
            .ok_or(TemporalError::DateArithmeticOverflow)
    }

    pub fn year(self) -> i32 {
        self.0.year()
    }

    pub fn month(self) -> u32 {
        self.0.month()
    }
}

impl fmt::Display for EffectiveDate {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

impl FromStr for EffectiveDate {
    type Err = TemporalError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::parse_iso(value)
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct TimeZoneId {
    canonical_name: Box<str>,
    zone: Tz,
}

impl TimeZoneId {
    pub fn parse(value: &str) -> Result<Self, TemporalError> {
        let zone = value
            .parse::<Tz>()
            .map_err(|_| TemporalError::InvalidTimeZone(value.to_owned()))?;

        Ok(Self {
            canonical_name: zone.name().into(),
            zone,
        })
    }

    pub fn as_str(&self) -> &str {
        &self.canonical_name
    }

    pub const fn as_tz(&self) -> Tz {
        self.zone
    }
}

impl fmt::Display for TimeZoneId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for TimeZoneId {
    type Err = TemporalError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::parse(value)
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Weekday {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum LocalPeriodKey {
    Day(EffectiveDate),
    Week {
        starts_on: EffectiveDate,
        week_start: Weekday,
    },
    Month {
        year: i32,
        month: u8,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DateInterval {
    starts_on: EffectiveDate,
    ends_before: EffectiveDate,
}

impl DateInterval {
    pub fn new(
        starts_on: EffectiveDate,
        ends_before: EffectiveDate,
    ) -> Result<Self, TemporalError> {
        if ends_before <= starts_on {
            return Err(TemporalError::InvalidEffectiveRange);
        }
        Ok(Self {
            starts_on,
            ends_before,
        })
    }

    pub const fn starts_on(self) -> EffectiveDate {
        self.starts_on
    }

    pub const fn ends_before(self) -> EffectiveDate {
        self.ends_before
    }

    pub fn contains(self, date: EffectiveDate) -> bool {
        date >= self.starts_on && date < self.ends_before
    }
}

impl LocalPeriodKey {
    pub fn month(year: i32, month: u8) -> Result<Self, TemporalError> {
        if !(1..=12).contains(&month) {
            return Err(TemporalError::InvalidEffectiveDate(format!(
                "{year:04}-{month:02}"
            )));
        }
        Ok(Self::Month { year, month })
    }
}

impl fmt::Display for LocalPeriodKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Day(date) => write!(formatter, "day:{date}"),
            Self::Week {
                starts_on,
                week_start,
            } => write!(formatter, "week:{starts_on}:{week_start:?}"),
            Self::Month { year, month } => write!(formatter, "month:{year:04}-{month:02}"),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UtcWindow {
    starts_at: UtcInstant,
    ends_at: UtcInstant,
}

impl UtcWindow {
    pub fn new(starts_at: UtcInstant, ends_at: UtcInstant) -> Result<Self, TemporalError> {
        if ends_at <= starts_at {
            return Err(TemporalError::InvalidUtcWindow);
        }
        Ok(Self { starts_at, ends_at })
    }

    pub const fn starts_at(self) -> UtcInstant {
        self.starts_at
    }

    pub const fn ends_at(self) -> UtcInstant {
        self.ends_at
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EffectiveDateRange {
    starts_on: EffectiveDate,
    ends_before: Option<EffectiveDate>,
}

impl EffectiveDateRange {
    pub fn new(
        starts_on: EffectiveDate,
        ends_before: Option<EffectiveDate>,
    ) -> Result<Self, TemporalError> {
        if ends_before.is_some_and(|end| end <= starts_on) {
            return Err(TemporalError::InvalidEffectiveRange);
        }
        Ok(Self {
            starts_on,
            ends_before,
        })
    }

    pub const fn starts_on(self) -> EffectiveDate {
        self.starts_on
    }

    pub const fn ends_before(self) -> Option<EffectiveDate> {
        self.ends_before
    }

    pub fn contains(self, date: EffectiveDate) -> bool {
        date >= self.starts_on && self.ends_before.is_none_or(|end| date < end)
    }

    pub fn overlaps(self, other: Self) -> bool {
        self.ends_before.is_none_or(|end| other.starts_on < end)
            && other.ends_before.is_none_or(|end| self.starts_on < end)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temporal_values_keep_their_semantics_explicit() {
        let instant =
            UtcInstant::parse_rfc3339("2026-07-30T10:15:30+02:00").expect("valid recorded instant");
        assert_eq!(instant.to_string(), "2026-07-30T08:15:30.000Z");

        let cairo = TimeZoneId::parse("Africa/Cairo").expect("known IANA zone");
        assert_eq!(cairo.as_str(), "Africa/Cairo");
        assert!(TimeZoneId::parse("Cairo").is_err());

        let date = EffectiveDate::from_ymd(2026, 7, 30).expect("valid date");
        assert_eq!(LocalPeriodKey::Day(date).to_string(), "day:2026-07-30");
    }

    #[test]
    fn effective_ranges_are_half_open_and_detect_overlap() {
        let first = EffectiveDateRange::new(
            "2026-01-01".parse().unwrap(),
            Some("2026-02-01".parse().unwrap()),
        )
        .unwrap();
        let next = EffectiveDateRange::new("2026-02-01".parse().unwrap(), None).unwrap();

        assert!(first.contains("2026-01-31".parse().unwrap()));
        assert!(!first.contains("2026-02-01".parse().unwrap()));
        assert!(!first.overlaps(next));
    }
}
