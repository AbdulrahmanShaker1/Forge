//! Pure, lazy materialization policy for schedule occurrences.

use crate::{
    habit::{Habit, TrackingMode},
    identity::{HabitId, OccurrenceId, ScheduleRevisionId, TargetRevisionId},
    progress::{NewOccurrence, Occurrence, OccurrenceError, RequiredAmount},
    revision::{EffectiveRevisionHistory, TargetDefinition, TargetRevision},
    schedule::{MonthDay, Schedule, ScheduleRevision},
    temporal::{
        DateInterval, EffectiveDate, LocalPeriodKey, TemporalError, TimeZoneId, UtcInstant,
        UtcWindow, Weekday,
    },
};
use chrono::{Datelike, Duration, LocalResult, NaiveDate, NaiveDateTime, TimeZone, Timelike, Utc};
use std::{collections::BTreeSet, error::Error, fmt};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OccurrencePolicyError {
    MissingScheduleRevision(EffectiveDate),
    MissingTargetRevision(EffectiveDate),
    TrackingTargetMismatch,
    Temporal(TemporalError),
    InvalidOccurrence(OccurrenceError),
}

impl fmt::Display for OccurrencePolicyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingScheduleRevision(date) => {
                write!(formatter, "no schedule revision applies on {date}")
            }
            Self::MissingTargetRevision(date) => {
                write!(formatter, "no target revision applies on {date}")
            }
            Self::TrackingTargetMismatch => {
                formatter.write_str("habit tracking mode and target revision are incompatible")
            }
            Self::Temporal(error) => error.fmt(formatter),
            Self::InvalidOccurrence(error) => error.fmt(formatter),
        }
    }
}

impl Error for OccurrencePolicyError {}

impl From<TemporalError> for OccurrencePolicyError {
    fn from(value: TemporalError) -> Self {
        Self::Temporal(value)
    }
}

impl From<OccurrenceError> for OccurrencePolicyError {
    fn from(value: OccurrenceError) -> Self {
        Self::InvalidOccurrence(value)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OccurrenceDraft {
    pub habit_id: HabitId,
    pub schedule_revision_id: ScheduleRevisionId,
    pub target_revision_id: TargetRevisionId,
    pub window: UtcWindow,
    pub effective_local_date: EffectiveDate,
    pub local_period_key: LocalPeriodKey,
    pub schedule_timezone: TimeZoneId,
    pub required_amount: RequiredAmount,
    pub minimum_distinct_dates: Option<u8>,
}

impl OccurrenceDraft {
    pub fn materialize(
        self,
        id: OccurrenceId,
        generated_at: UtcInstant,
    ) -> Result<Occurrence, OccurrenceError> {
        Occurrence::new(NewOccurrence {
            id,
            habit_id: self.habit_id,
            schedule_revision_id: self.schedule_revision_id,
            target_revision_id: self.target_revision_id,
            window: self.window,
            effective_local_date: self.effective_local_date,
            local_period_key: self.local_period_key,
            schedule_timezone: self.schedule_timezone,
            required_amount: self.required_amount,
            minimum_distinct_dates: self.minimum_distinct_dates,
            generated_at,
        })
    }
}

/// Returns the real local due date for a configured monthly day.
///
/// SDS §11.2 makes the month-day policy part of each schedule revision, and
/// SDS §19.2 specifies the MVP policy: if that day is absent, clamp to the
/// month's final local day. A day 31 schedule is therefore due April 30 and
/// February 28/29; it never rolls into the following month.
pub fn clamp_monthly_due_date(
    year: i32,
    month: u32,
    configured_day: MonthDay,
) -> Result<EffectiveDate, TemporalError> {
    let first = NaiveDate::from_ymd_opt(year, month, 1)
        .ok_or_else(|| TemporalError::InvalidEffectiveDate(format!("{year:04}-{month:02}-01")))?;
    let next_month = if month == 12 {
        NaiveDate::from_ymd_opt(
            year.checked_add(1)
                .ok_or(TemporalError::DateArithmeticOverflow)?,
            1,
            1,
        )
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)
    }
    .ok_or(TemporalError::DateArithmeticOverflow)?;
    let last_day = next_month
        .pred_opt()
        .ok_or(TemporalError::DateArithmeticOverflow)?
        .day();
    let day = u32::from(configured_day.value()).min(last_day);

    EffectiveDate::from_ymd(first.year(), first.month(), day)
}

pub fn generate_occurrence_drafts(
    habit: &Habit,
    schedules: &EffectiveRevisionHistory<ScheduleRevision>,
    targets: &EffectiveRevisionHistory<TargetRevision>,
    inspected_dates: DateInterval,
) -> Result<Vec<OccurrenceDraft>, OccurrencePolicyError> {
    let mut drafts = Vec::new();
    let mut generated_keys = BTreeSet::new();
    let mut inspected_date = inspected_dates.starts_on();

    while inspected_date < inspected_dates.ends_before() {
        let tentative_revision = match schedules.effective_on(inspected_date) {
            Some(revision) => revision,
            None => {
                inspected_date = inspected_date.checked_add_days(1)?;
                continue;
            }
        };
        let period_anchor = period_anchor(
            inspected_date,
            tentative_revision.schedule(),
            tentative_revision.week_start(),
        )?;
        let schedule_revision = schedules
            .effective_on(period_anchor)
            .unwrap_or(tentative_revision);

        if let Schedule::SelectedWeekdays { weekdays } = schedule_revision.schedule() {
            if !weekdays.contains(domain_weekday(period_anchor)) {
                inspected_date = inspected_date.checked_add_days(1)?;
                continue;
            }
        }

        let period_began_while_active = habit.is_obligation_active_on(period_anchor);
        let became_active_during_period = habit.is_obligation_active_on(inspected_date);
        if period_began_while_active || became_active_during_period {
            if let Some(draft) = draft_for_period(habit, schedule_revision, targets, period_anchor)?
            {
                if generated_keys.insert(draft.local_period_key) {
                    drafts.push(draft);
                }
            }
        }

        inspected_date = inspected_date.checked_add_days(1)?;
    }

    drafts.sort_by_key(|draft| draft.window.starts_at());
    Ok(drafts)
}

fn draft_for_period(
    habit: &Habit,
    schedule_revision: &ScheduleRevision,
    targets: &EffectiveRevisionHistory<TargetRevision>,
    period_anchor: EffectiveDate,
) -> Result<Option<OccurrenceDraft>, OccurrencePolicyError> {
    let (natural_start, local_end, effective_local_date, local_period_key) =
        local_period(schedule_revision, period_anchor)?;
    let local_start = natural_start
        .max(schedule_revision.effective_range().starts_on())
        .max(habit.start_date());
    if local_start >= local_end {
        return Ok(None);
    }

    let target_revision = targets
        .effective_on(local_start)
        .ok_or(OccurrencePolicyError::MissingTargetRevision(local_start))?;
    let (required_amount, minimum_distinct_dates) = requirement(
        habit.tracking_mode(),
        schedule_revision.schedule(),
        target_revision.definition(),
    )?;
    let window = utc_window(local_start, local_end, schedule_revision.timezone())?;

    Ok(Some(OccurrenceDraft {
        habit_id: habit.id(),
        schedule_revision_id: schedule_revision.id(),
        target_revision_id: target_revision.id(),
        window,
        effective_local_date,
        local_period_key,
        schedule_timezone: schedule_revision.timezone().clone(),
        required_amount,
        minimum_distinct_dates,
    }))
}

fn requirement(
    tracking_mode: TrackingMode,
    schedule: Schedule,
    target: TargetDefinition,
) -> Result<(RequiredAmount, Option<u8>), OccurrencePolicyError> {
    let minimum_distinct_dates = match schedule {
        Schedule::TimesPerWeek { quota } => Some(quota.value()),
        _ => None,
    };

    match (tracking_mode, target) {
        (TrackingMode::Binary, TargetDefinition::Binary) => Ok((
            RequiredAmount::BinaryUnits(minimum_distinct_dates.unwrap_or(1)),
            minimum_distinct_dates,
        )),
        (TrackingMode::Measurable, TargetDefinition::Measurable { target, .. }) => {
            Ok((RequiredAmount::Measurable(target), minimum_distinct_dates))
        }
        _ => Err(OccurrencePolicyError::TrackingTargetMismatch),
    }
}

fn period_anchor(
    inspected_date: EffectiveDate,
    schedule: Schedule,
    week_start: Weekday,
) -> Result<EffectiveDate, TemporalError> {
    match schedule {
        Schedule::Daily | Schedule::SelectedWeekdays { .. } => Ok(inspected_date),
        Schedule::Weekly | Schedule::TimesPerWeek { .. } => {
            week_starts_on(inspected_date, week_start)
        }
        Schedule::Monthly { .. } => {
            EffectiveDate::from_ymd(inspected_date.year(), inspected_date.month(), 1)
        }
    }
}

fn local_period(
    revision: &ScheduleRevision,
    anchor: EffectiveDate,
) -> Result<(EffectiveDate, EffectiveDate, EffectiveDate, LocalPeriodKey), OccurrencePolicyError> {
    match revision.schedule() {
        Schedule::Daily => {
            let end = anchor.checked_add_days(1)?;
            Ok((anchor, end, anchor, LocalPeriodKey::Day(anchor)))
        }
        Schedule::SelectedWeekdays { weekdays } => {
            debug_assert!(weekdays.contains(domain_weekday(anchor)));
            let end = anchor.checked_add_days(1)?;
            Ok((anchor, end, anchor, LocalPeriodKey::Day(anchor)))
        }
        Schedule::Weekly | Schedule::TimesPerWeek { .. } => {
            let end = anchor.checked_add_days(7)?;
            let due_date = end.checked_sub_days(1)?;
            Ok((
                anchor,
                end,
                due_date,
                LocalPeriodKey::Week {
                    starts_on: anchor,
                    week_start: revision.week_start(),
                },
            ))
        }
        Schedule::Monthly { target_day } => {
            let due_date = clamp_monthly_due_date(anchor.year(), anchor.month(), target_day)?;
            let end = due_date.checked_add_days(1)?;
            Ok((
                anchor,
                end,
                due_date,
                LocalPeriodKey::month(anchor.year(), anchor.month() as u8)?,
            ))
        }
    }
}

fn week_starts_on(
    date: EffectiveDate,
    configured_start: Weekday,
) -> Result<EffectiveDate, TemporalError> {
    let date_index = domain_weekday(date) as i64;
    let start_index = configured_start as i64;
    let days_since_start = (date_index - start_index).rem_euclid(7);
    date.checked_sub_days(days_since_start as u64)
}

fn domain_weekday(date: EffectiveDate) -> Weekday {
    match date.as_date().weekday() {
        chrono::Weekday::Mon => Weekday::Monday,
        chrono::Weekday::Tue => Weekday::Tuesday,
        chrono::Weekday::Wed => Weekday::Wednesday,
        chrono::Weekday::Thu => Weekday::Thursday,
        chrono::Weekday::Fri => Weekday::Friday,
        chrono::Weekday::Sat => Weekday::Saturday,
        chrono::Weekday::Sun => Weekday::Sunday,
    }
}

fn utc_window(
    local_start: EffectiveDate,
    local_end: EffectiveDate,
    timezone: &TimeZoneId,
) -> Result<UtcWindow, OccurrencePolicyError> {
    UtcWindow::new(
        local_day_boundary(local_start, timezone)?,
        local_day_boundary(local_end, timezone)?,
    )
    .map_err(Into::into)
}

fn local_day_boundary(
    date: EffectiveDate,
    timezone: &TimeZoneId,
) -> Result<UtcInstant, OccurrencePolicyError> {
    let midnight = date
        .as_date()
        .and_hms_opt(0, 0, 0)
        .ok_or(TemporalError::DateArithmeticOverflow)?;
    let local = first_valid_local_instant(midnight, timezone)?;
    Ok(UtcInstant::from_datetime(local.with_timezone(&Utc)))
}

fn first_valid_local_instant(
    initial: NaiveDateTime,
    timezone: &TimeZoneId,
) -> Result<chrono::DateTime<chrono_tz::Tz>, OccurrencePolicyError> {
    let mut candidate = initial;
    for _ in 0..=(48 * 60) {
        match timezone.as_tz().from_local_datetime(&candidate) {
            LocalResult::Single(value) => return Ok(value),
            LocalResult::Ambiguous(first, second) => return Ok(first.min(second)),
            LocalResult::None => {
                candidate = candidate
                    .checked_add_signed(Duration::minutes(1))
                    .ok_or(TemporalError::DateArithmeticOverflow)?;
                candidate = candidate
                    .with_second(0)
                    .ok_or(TemporalError::DateArithmeticOverflow)?;
            }
        }
    }
    Err(OccurrencePolicyError::Temporal(
        TemporalError::InvalidEffectiveDate(initial.date().to_string()),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn monthly_clamp_never_rolls_into_the_next_month() {
        let day_31 = MonthDay::new(31).unwrap();
        assert_eq!(
            clamp_monthly_due_date(2026, 4, day_31).unwrap().to_string(),
            "2026-04-30"
        );
        assert_eq!(
            clamp_monthly_due_date(2026, 2, day_31).unwrap().to_string(),
            "2026-02-28"
        );
        assert_eq!(
            clamp_monthly_due_date(2028, 2, day_31).unwrap().to_string(),
            "2028-02-29"
        );
    }
}
