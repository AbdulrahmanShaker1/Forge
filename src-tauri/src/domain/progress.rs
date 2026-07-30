//! Occurrences, append-oriented progress facts, and rebuildable resolution types.

use crate::{
    audit::{AuditActor, ChangeSource},
    identity::{
        DeviceId, HabitId, OccurrenceId, OccurrenceNoteId, OccurrenceResolutionId, ProgressEventId,
        ScheduleRevisionId, SyncOperationId, TargetRevisionId,
    },
    measurement::ScaledValue,
    temporal::{EffectiveDate, LocalPeriodKey, TimeZoneId, UtcInstant, UtcWindow},
};
use std::{error::Error, fmt};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RequiredAmount {
    BinaryUnits(u8),
    Measurable(ScaledValue),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OccurrenceError {
    NonPositiveRequiredAmount,
}

impl fmt::Display for OccurrenceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonPositiveRequiredAmount => {
                formatter.write_str("occurrence required amount must be positive")
            }
        }
    }
}

impl Error for OccurrenceError {}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Occurrence {
    pub id: OccurrenceId,
    pub habit_id: HabitId,
    pub schedule_revision_id: ScheduleRevisionId,
    pub target_revision_id: TargetRevisionId,
    pub window: UtcWindow,
    pub effective_local_date: EffectiveDate,
    pub local_period_key: LocalPeriodKey,
    pub schedule_timezone: TimeZoneId,
    pub required_amount: RequiredAmount,
    pub minimum_distinct_dates: Option<u8>,
    pub generated_at: UtcInstant,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NewOccurrence {
    pub id: OccurrenceId,
    pub habit_id: HabitId,
    pub schedule_revision_id: ScheduleRevisionId,
    pub target_revision_id: TargetRevisionId,
    pub window: UtcWindow,
    pub effective_local_date: EffectiveDate,
    pub local_period_key: LocalPeriodKey,
    pub schedule_timezone: TimeZoneId,
    pub required_amount: RequiredAmount,
    pub minimum_distinct_dates: Option<u8>,
    pub generated_at: UtcInstant,
}

impl Occurrence {
    pub fn new(input: NewOccurrence) -> Result<Self, OccurrenceError> {
        let is_non_positive = match input.required_amount {
            RequiredAmount::BinaryUnits(units) => units == 0,
            RequiredAmount::Measurable(value) => value.scaled_units() <= 0,
        };
        if is_non_positive {
            return Err(OccurrenceError::NonPositiveRequiredAmount);
        }

        Ok(Self {
            id: input.id,
            habit_id: input.habit_id,
            schedule_revision_id: input.schedule_revision_id,
            target_revision_id: input.target_revision_id,
            window: input.window,
            effective_local_date: input.effective_local_date,
            local_period_key: input.local_period_key,
            schedule_timezone: input.schedule_timezone,
            required_amount: input.required_amount,
            minimum_distinct_dates: input.minimum_distinct_dates,
            generated_at: input.generated_at,
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProgressEventKind {
    BinaryCompleted,
    BinaryIncomplete,
    AntiHabitSuccess,
    AntiHabitOccurred,
    MeasurableAdded(ScaledValue),
    MeasurableTotalCorrected(ScaledValue),
    Excused,
    ExcusalRevoked,
    Retracted,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProgressEvent {
    pub id: ProgressEventId,
    pub occurrence_id: OccurrenceId,
    pub habit_id: HabitId,
    pub kind: ProgressEventKind,
    pub effective_date: EffectiveDate,
    pub recorded_at: UtcInstant,
    pub actor: AuditActor,
    pub device_id: DeviceId,
    pub source: ChangeSource,
    pub note_id: Option<OccurrenceNoteId>,
    pub supersedes_id: Option<ProgressEventId>,
    pub sync_operation_id: Option<SyncOperationId>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResolutionState {
    Unknown,
    Success,
    ExplicitFailure,
    AntiHabitOccurred,
    Partial,
    Excused,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OccurrenceResolution {
    pub id: OccurrenceResolutionId,
    pub occurrence_id: OccurrenceId,
    pub state: ResolutionState,
    pub resolved_total: Option<ScaledValue>,
    pub calculated_revision: u64,
    pub calculated_at: UtcInstant,
}

impl OccurrenceResolution {
    pub const fn is_success(&self) -> bool {
        matches!(self.state, ResolutionState::Success)
    }

    pub const fn is_eligible(&self) -> bool {
        !matches!(self.state, ResolutionState::Excused)
    }
}
