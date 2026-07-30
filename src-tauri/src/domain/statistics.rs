//! Pure derived completion, streak, consistency, and perfect-period policies.

use crate::{
    measurement::ScaledValue,
    progress::{Occurrence, RequiredAmount, ResolutionState},
    resolution_policy::ProgressReduction,
    temporal::{DateInterval, UtcInstant},
};
use std::{error::Error, fmt};

#[derive(Clone, Copy, Debug)]
pub struct OccurrenceRecord<'a> {
    pub occurrence: &'a Occurrence,
    pub reduction: &'a ProgressReduction,
    pub is_derived_parent: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChildOutcome {
    NotScheduled,
    Resolved(ResolutionState),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ParentStatus {
    NotEligible,
    Success,
    Incomplete,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ParentDerivation {
    pub status: ParentStatus,
}

impl ParentDerivation {
    /// Derived parents never add a second completion to global additive totals.
    pub const fn global_completion_credit(self) -> u8 {
        0
    }
}

pub fn derive_parent_completion(children: &[ChildOutcome]) -> ParentDerivation {
    let eligible: Vec<_> = children
        .iter()
        .filter_map(|outcome| match outcome {
            ChildOutcome::NotScheduled | ChildOutcome::Resolved(ResolutionState::Excused) => None,
            ChildOutcome::Resolved(state) => Some(*state),
        })
        .collect();

    let status = if eligible.is_empty() {
        ParentStatus::NotEligible
    } else if eligible
        .iter()
        .all(|state| *state == ResolutionState::Success)
    {
        ParentStatus::Success
    } else {
        ParentStatus::Incomplete
    };

    ParentDerivation { status }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OccurrenceStanding {
    Future,
    Success,
    Excused,
    OnTrack,
    Broken,
}

pub fn occurrence_standing(
    occurrence: &Occurrence,
    reduction: &ProgressReduction,
    as_of: UtcInstant,
) -> OccurrenceStanding {
    if as_of < occurrence.window.starts_at() {
        return OccurrenceStanding::Future;
    }
    if reduction.state == ResolutionState::Excused {
        return OccurrenceStanding::Excused;
    }
    if reduction.state == ResolutionState::Success {
        return OccurrenceStanding::Success;
    }

    if as_of < occurrence.window.ends_at() {
        if matches!(
            reduction.state,
            ResolutionState::ExplicitFailure | ResolutionState::AntiHabitOccurred
        ) {
            OccurrenceStanding::Broken
        } else {
            OccurrenceStanding::OnTrack
        }
    } else {
        OccurrenceStanding::Broken
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StreakStatus {
    NoHistory,
    Active,
    OnTrack,
    Broken,
    Paused,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StreakSummary {
    pub current: u32,
    pub longest: u32,
    pub status: StreakStatus,
}

pub fn calculate_streaks(
    records: &[OccurrenceRecord<'_>],
    inactive_boundaries: &[UtcInstant],
    as_of: UtcInstant,
) -> StreakSummary {
    #[derive(Clone, Copy)]
    enum Entry<'a> {
        Occurrence(OccurrenceRecord<'a>),
        Inactive(UtcInstant),
    }

    let mut entries: Vec<_> = records
        .iter()
        .copied()
        .filter(|record| !record.is_derived_parent)
        .map(Entry::Occurrence)
        .chain(inactive_boundaries.iter().copied().map(Entry::Inactive))
        .collect();
    entries.sort_by_key(|entry| match entry {
        Entry::Occurrence(record) => record.occurrence.window.ends_at(),
        Entry::Inactive(at) => *at,
    });

    let mut current = 0_u32;
    let mut longest = 0_u32;
    let mut status = StreakStatus::NoHistory;
    let mut reset_before_next_eligible = false;

    for entry in entries {
        match entry {
            Entry::Inactive(at) if at <= as_of => {
                status = StreakStatus::Paused;
                reset_before_next_eligible = true;
            }
            Entry::Inactive(_) => {}
            Entry::Occurrence(record) => {
                let standing = occurrence_standing(record.occurrence, record.reduction, as_of);
                if matches!(standing, OccurrenceStanding::Future) {
                    continue;
                }
                if matches!(standing, OccurrenceStanding::Excused) {
                    continue;
                }
                if reset_before_next_eligible {
                    current = 0;
                    reset_before_next_eligible = false;
                }

                match standing {
                    OccurrenceStanding::Success => {
                        current = current.saturating_add(1);
                        longest = longest.max(current);
                        status = StreakStatus::Active;
                    }
                    OccurrenceStanding::OnTrack => {
                        status = StreakStatus::OnTrack;
                    }
                    OccurrenceStanding::Broken => {
                        current = 0;
                        status = StreakStatus::Broken;
                    }
                    OccurrenceStanding::Future | OccurrenceStanding::Excused => {}
                }
            }
        }
    }

    StreakSummary {
        current,
        longest,
        status,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Ratio {
    numerator: i128,
    denominator: i128,
}

impl Ratio {
    pub fn new(numerator: i128, denominator: i128) -> Result<Self, StatisticsError> {
        if denominator <= 0 || numerator < 0 {
            return Err(StatisticsError::InvalidRatio);
        }
        let divisor = greatest_common_divisor(numerator, denominator);
        Ok(Self {
            numerator: numerator / divisor,
            denominator: denominator / divisor,
        })
    }

    pub const fn numerator(self) -> i128 {
        self.numerator
    }

    pub const fn denominator(self) -> i128 {
        self.denominator
    }

    pub fn checked_add(self, other: Self) -> Result<Self, StatisticsError> {
        let numerator = self
            .numerator
            .checked_mul(other.denominator)
            .and_then(|left| {
                other
                    .numerator
                    .checked_mul(self.denominator)
                    .and_then(|right| left.checked_add(right))
            })
            .ok_or(StatisticsError::ArithmeticOverflow)?;
        let denominator = self
            .denominator
            .checked_mul(other.denominator)
            .ok_or(StatisticsError::ArithmeticOverflow)?;
        Self::new(numerator, denominator)
    }

    pub fn divided_by(self, divisor: u32) -> Result<Self, StatisticsError> {
        let denominator = self
            .denominator
            .checked_mul(i128::from(divisor))
            .ok_or(StatisticsError::ArithmeticOverflow)?;
        Self::new(self.numerator, denominator)
    }

    pub fn min(self, other: Self) -> Self {
        if self.numerator * other.denominator <= other.numerator * self.denominator {
            self
        } else {
            other
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StatisticsError {
    InvalidRatio,
    ArithmeticOverflow,
    MeasurementScaleMismatch,
}

impl fmt::Display for StatisticsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRatio => formatter.write_str("ratio terms are invalid"),
            Self::ArithmeticOverflow => formatter.write_str("statistics arithmetic overflow"),
            Self::MeasurementScaleMismatch => {
                formatter.write_str("resolved measurable total has an incompatible scale")
            }
        }
    }
}

impl Error for StatisticsError {}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ConsistencySummary {
    pub adherence: Option<Ratio>,
    pub logging_coverage: Option<Ratio>,
    pub eligible_occurrences: u32,
    pub successful_occurrences: u32,
}

pub fn calculate_consistency(
    records: &[OccurrenceRecord<'_>],
    interval: DateInterval,
    as_of: UtcInstant,
) -> Result<ConsistencySummary, StatisticsError> {
    let eligible: Vec<_> = records
        .iter()
        .filter(|record| {
            !record.is_derived_parent
                && interval.contains(record.occurrence.effective_local_date)
                && record.occurrence.window.ends_at() <= as_of
                && record.reduction.state != ResolutionState::Excused
        })
        .collect();

    if eligible.is_empty() {
        return Ok(ConsistencySummary {
            adherence: None,
            logging_coverage: None,
            eligible_occurrences: 0,
            successful_occurrences: 0,
        });
    }

    let mut adherence_sum = Ratio::new(0, 1)?;
    let mut explicitly_resolved = 0_u32;
    let mut successful = 0_u32;
    for record in &eligible {
        adherence_sum = adherence_sum
            .checked_add(occurrence_adherence(record.occurrence, record.reduction)?)?;
        explicitly_resolved += u32::from(record.reduction.is_explicitly_resolved());
        successful += u32::from(record.reduction.is_success());
    }

    let count = u32::try_from(eligible.len()).map_err(|_| StatisticsError::ArithmeticOverflow)?;
    Ok(ConsistencySummary {
        adherence: Some(adherence_sum.divided_by(count)?),
        logging_coverage: Some(Ratio::new(
            i128::from(explicitly_resolved),
            i128::from(count),
        )?),
        eligible_occurrences: count,
        successful_occurrences: successful,
    })
}

fn occurrence_adherence(
    occurrence: &Occurrence,
    reduction: &ProgressReduction,
) -> Result<Ratio, StatisticsError> {
    match reduction.state {
        ResolutionState::Success => return Ratio::new(1, 1),
        ResolutionState::Unknown
        | ResolutionState::ExplicitFailure
        | ResolutionState::AntiHabitOccurred
        | ResolutionState::Excused => return Ratio::new(0, 1),
        ResolutionState::Partial => {}
    }

    match occurrence.required_amount {
        RequiredAmount::BinaryUnits(required) => Ratio::new(
            i128::from(reduction.successful_binary_units.min(required)),
            i128::from(required),
        ),
        RequiredAmount::Measurable(target) => {
            let total = reduction
                .resolved_total
                .unwrap_or_else(|| ScaledValue::from_scaled_units(0, target.scale()));
            if total.scale() != target.scale() {
                return Err(StatisticsError::MeasurementScaleMismatch);
            }
            let achieved = total.scaled_units().clamp(0, target.scaled_units());
            let measured = Ratio::new(i128::from(achieved), i128::from(target.scaled_units()))?;
            let date_quota = occurrence.minimum_distinct_dates.map(|quota| {
                Ratio::new(
                    i128::from(reduction.distinct_progress_dates.min(quota)),
                    i128::from(quota),
                )
            });
            match date_quota {
                Some(quota) => Ok(measured.min(quota?)),
                None => Ok(measured),
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PerfectPeriodStatus {
    NoObligations,
    OnTrack,
    Perfect,
    Incomplete,
}

pub fn evaluate_perfect_period(
    records: &[OccurrenceRecord<'_>],
    interval: DateInterval,
    as_of: UtcInstant,
) -> PerfectPeriodStatus {
    let eligible: Vec<_> = records
        .iter()
        .filter(|record| {
            !record.is_derived_parent
                && interval.contains(record.occurrence.effective_local_date)
                && record.reduction.state != ResolutionState::Excused
        })
        .collect();

    if eligible.is_empty() {
        return PerfectPeriodStatus::NoObligations;
    }

    let mut has_open = false;
    for record in eligible {
        match occurrence_standing(record.occurrence, record.reduction, as_of) {
            OccurrenceStanding::Success => {
                has_open |= as_of < record.occurrence.window.ends_at();
            }
            OccurrenceStanding::OnTrack | OccurrenceStanding::Future => {
                has_open = true;
            }
            OccurrenceStanding::Broken => return PerfectPeriodStatus::Incomplete,
            OccurrenceStanding::Excused => {}
        }
    }

    if has_open {
        PerfectPeriodStatus::OnTrack
    } else {
        PerfectPeriodStatus::Perfect
    }
}

fn greatest_common_divisor(mut left: i128, mut right: i128) -> i128 {
    if left == 0 {
        return right.max(1);
    }
    while right != 0 {
        let remainder = left % right;
        left = right;
        right = remainder;
    }
    left.abs().max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ratios_remain_exact() {
        let half = Ratio::new(1, 2).unwrap();
        let third = Ratio::new(1, 3).unwrap();
        assert_eq!(half.checked_add(third).unwrap(), Ratio::new(5, 6).unwrap());
    }
}
