//! Appendix A.1 event reduction and explicit occurrence resolution.

use crate::{
    habit::{HabitKind, TrackingMode},
    identity::ProgressEventId,
    measurement::{MeasurementError, ScaledValue},
    progress::{Occurrence, ProgressEvent, ProgressEventKind, RequiredAmount, ResolutionState},
    temporal::EffectiveDate,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ResolutionError {
    EventOccurrenceMismatch(ProgressEventId),
    EventHabitMismatch(ProgressEventId),
    MissingSupersededEvent(ProgressEventId),
    NonCausalSupersession(ProgressEventId),
    RetractionWithoutTarget(ProgressEventId),
    IncompatibleEvent(ProgressEventId),
    RequirementTrackingMismatch,
    Measurement(MeasurementError),
}

impl fmt::Display for ResolutionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EventOccurrenceMismatch(id) => {
                write!(
                    formatter,
                    "progress event {id} belongs to another occurrence"
                )
            }
            Self::EventHabitMismatch(id) => {
                write!(formatter, "progress event {id} belongs to another habit")
            }
            Self::MissingSupersededEvent(id) => {
                write!(formatter, "progress event {id} supersedes an absent event")
            }
            Self::NonCausalSupersession(id) => {
                write!(
                    formatter,
                    "progress event {id} does not supersede an earlier event"
                )
            }
            Self::RetractionWithoutTarget(id) => {
                write!(formatter, "retraction event {id} has no superseded target")
            }
            Self::IncompatibleEvent(id) => {
                write!(
                    formatter,
                    "progress event {id} is incompatible with this habit"
                )
            }
            Self::RequirementTrackingMismatch => {
                formatter.write_str("occurrence requirement and tracking mode are incompatible")
            }
            Self::Measurement(error) => error.fmt(formatter),
        }
    }
}

impl Error for ResolutionError {}

impl From<MeasurementError> for ResolutionError {
    fn from(value: MeasurementError) -> Self {
        Self::Measurement(value)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProgressReduction {
    pub state: ResolutionState,
    pub resolved_total: Option<ScaledValue>,
    pub successful_binary_units: u8,
    pub distinct_progress_dates: u8,
    pub active_event_count: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AntiHabitObservation {
    DidNotOccur,
    Occurred,
}

pub fn anti_habit_observation(reduction: &ProgressReduction) -> Option<AntiHabitObservation> {
    match reduction.state {
        ResolutionState::Success => Some(AntiHabitObservation::DidNotOccur),
        ResolutionState::AntiHabitOccurred => Some(AntiHabitObservation::Occurred),
        _ => None,
    }
}

impl ProgressReduction {
    pub const fn is_success(&self) -> bool {
        matches!(self.state, ResolutionState::Success)
    }

    pub const fn is_excused(&self) -> bool {
        matches!(self.state, ResolutionState::Excused)
    }

    pub const fn is_explicitly_resolved(&self) -> bool {
        !matches!(self.state, ResolutionState::Unknown)
    }
}

pub fn reduce_progress_events(
    occurrence: &Occurrence,
    habit_kind: HabitKind,
    tracking_mode: TrackingMode,
    events: &[ProgressEvent],
) -> Result<ProgressReduction, ResolutionError> {
    let active = active_events(occurrence, events)?;

    if active_excusal(&active) {
        return Ok(ProgressReduction {
            state: ResolutionState::Excused,
            resolved_total: None,
            successful_binary_units: 0,
            distinct_progress_dates: 0,
            active_event_count: active.len(),
        });
    }

    match habit_kind {
        HabitKind::AntiHabit => reduce_anti_habit(occurrence, tracking_mode, &active),
        HabitKind::Habit => match tracking_mode {
            TrackingMode::Binary => reduce_binary_habit(occurrence, &active),
            TrackingMode::Measurable => reduce_measurable_habit(occurrence, &active),
        },
    }
}

fn active_events<'a>(
    occurrence: &Occurrence,
    events: &'a [ProgressEvent],
) -> Result<Vec<&'a ProgressEvent>, ResolutionError> {
    let mut ordered: Vec<_> = events.iter().collect();
    ordered.sort_by_key(|event| (event.recorded_at, event.id));

    let mut positions = BTreeMap::new();
    for (position, event) in ordered.iter().enumerate() {
        if event.occurrence_id != occurrence.id {
            return Err(ResolutionError::EventOccurrenceMismatch(event.id));
        }
        if event.habit_id != occurrence.habit_id {
            return Err(ResolutionError::EventHabitMismatch(event.id));
        }
        positions.insert(event.id, position);
    }

    let mut superseded = BTreeSet::new();
    for (position, event) in ordered.iter().enumerate() {
        if matches!(event.kind, ProgressEventKind::Retracted) && event.supersedes_id.is_none() {
            return Err(ResolutionError::RetractionWithoutTarget(event.id));
        }
        if let Some(target) = event.supersedes_id {
            let target_position = positions
                .get(&target)
                .ok_or(ResolutionError::MissingSupersededEvent(event.id))?;
            if *target_position >= position {
                return Err(ResolutionError::NonCausalSupersession(event.id));
            }
            superseded.insert(target);
        }
    }

    Ok(ordered
        .into_iter()
        .filter(|event| {
            !superseded.contains(&event.id) && !matches!(event.kind, ProgressEventKind::Retracted)
        })
        .collect())
}

fn active_excusal(events: &[&ProgressEvent]) -> bool {
    events
        .iter()
        .fold(false, |is_excused, event| match event.kind {
            ProgressEventKind::Excused => true,
            ProgressEventKind::ExcusalRevoked => false,
            _ => is_excused,
        })
}

fn reduce_binary_habit(
    occurrence: &Occurrence,
    events: &[&ProgressEvent],
) -> Result<ProgressReduction, ResolutionError> {
    let required_units = match occurrence.required_amount {
        RequiredAmount::BinaryUnits(units) => units,
        RequiredAmount::Measurable(_) => return Err(ResolutionError::RequirementTrackingMismatch),
    };

    if occurrence.minimum_distinct_dates.is_some() {
        let per_date = latest_binary_state_by_date(events, HabitKind::Habit, false)?;
        let successes = count_states(&per_date, BinaryState::Success);
        let has_explicit_failure = per_date
            .values()
            .any(|state| *state == BinaryState::Failure);
        let state = if successes >= required_units {
            ResolutionState::Success
        } else if successes > 0 {
            ResolutionState::Partial
        } else if has_explicit_failure {
            ResolutionState::ExplicitFailure
        } else {
            ResolutionState::Unknown
        };
        return Ok(binary_reduction(
            state,
            successes,
            per_date.len(),
            events.len(),
        ));
    }

    let latest = latest_binary_state(events, HabitKind::Habit, false)?;
    let state = match latest {
        Some(BinaryState::Success) => ResolutionState::Success,
        Some(BinaryState::Failure) => ResolutionState::ExplicitFailure,
        Some(BinaryState::Occurred) | None => ResolutionState::Unknown,
    };
    Ok(binary_reduction(
        state,
        u8::from(state == ResolutionState::Success),
        usize::from(latest.is_some()),
        events.len(),
    ))
}

fn reduce_anti_habit(
    occurrence: &Occurrence,
    tracking_mode: TrackingMode,
    events: &[&ProgressEvent],
) -> Result<ProgressReduction, ResolutionError> {
    let (resolved_total, progress_dates) = match tracking_mode {
        TrackingMode::Binary => (None, BTreeSet::new()),
        TrackingMode::Measurable => {
            let target = match occurrence.required_amount {
                RequiredAmount::Measurable(target) => target,
                RequiredAmount::BinaryUnits(_) => {
                    return Err(ResolutionError::RequirementTrackingMismatch);
                }
            };
            let measurable = reduce_measurable_total(events, target, true)?;
            (Some(measurable.total), measurable.positive_dates)
        }
    };

    let per_date = latest_binary_state_by_date(
        events,
        HabitKind::AntiHabit,
        tracking_mode == TrackingMode::Measurable,
    )?;
    let required_units = occurrence.minimum_distinct_dates.unwrap_or(1);
    let successes = count_states(&per_date, BinaryState::Success);
    let occurred = per_date
        .values()
        .any(|state| *state == BinaryState::Occurred);
    let state = if occurred {
        ResolutionState::AntiHabitOccurred
    } else if successes >= required_units {
        ResolutionState::Success
    } else if successes > 0 {
        ResolutionState::Partial
    } else {
        // Silence is always Unknown. There is intentionally no success default.
        ResolutionState::Unknown
    };

    Ok(ProgressReduction {
        state,
        resolved_total,
        successful_binary_units: successes,
        distinct_progress_dates: u8::try_from(progress_dates.len().max(per_date.len()))
            .unwrap_or(u8::MAX),
        active_event_count: events.len(),
    })
}

fn reduce_measurable_habit(
    occurrence: &Occurrence,
    events: &[&ProgressEvent],
) -> Result<ProgressReduction, ResolutionError> {
    let target = match occurrence.required_amount {
        RequiredAmount::Measurable(target) => target,
        RequiredAmount::BinaryUnits(_) => {
            return Err(ResolutionError::RequirementTrackingMismatch);
        }
    };
    let measurable = reduce_measurable_total(events, target, false)?;
    let has_required_dates = occurrence
        .minimum_distinct_dates
        .is_none_or(|quota| measurable.positive_dates.len() >= usize::from(quota));
    let state = if !measurable.has_progress {
        ResolutionState::Unknown
    } else if measurable.total >= target && has_required_dates {
        ResolutionState::Success
    } else {
        ResolutionState::Partial
    };

    Ok(ProgressReduction {
        state,
        resolved_total: Some(measurable.total),
        successful_binary_units: 0,
        distinct_progress_dates: u8::try_from(measurable.positive_dates.len()).unwrap_or(u8::MAX),
        active_event_count: events.len(),
    })
}

struct MeasurableReduction {
    total: ScaledValue,
    positive_dates: BTreeSet<EffectiveDate>,
    has_progress: bool,
}

fn reduce_measurable_total(
    events: &[&ProgressEvent],
    target: ScaledValue,
    allow_anti_habit_resolution: bool,
) -> Result<MeasurableReduction, ResolutionError> {
    let mut total = ScaledValue::from_scaled_units(0, target.scale());
    let mut positive_dates = BTreeSet::new();
    let mut has_progress = false;

    for event in events {
        match event.kind {
            ProgressEventKind::MeasurableAdded(amount) => {
                amount.ensure_scale(target.scale())?;
                total = total.checked_add(amount)?;
                has_progress = true;
                if amount.scaled_units() > 0 {
                    positive_dates.insert(event.effective_date);
                }
            }
            ProgressEventKind::MeasurableTotalCorrected(corrected_total) => {
                corrected_total.ensure_scale(target.scale())?;
                total = corrected_total;
                has_progress = true;
                if corrected_total.scaled_units() > 0 {
                    positive_dates.insert(event.effective_date);
                }
            }
            ProgressEventKind::Excused
            | ProgressEventKind::ExcusalRevoked
            | ProgressEventKind::Retracted => {}
            ProgressEventKind::AntiHabitSuccess | ProgressEventKind::AntiHabitOccurred
                if allow_anti_habit_resolution => {}
            _ => return Err(ResolutionError::IncompatibleEvent(event.id)),
        }
    }

    Ok(MeasurableReduction {
        total,
        positive_dates,
        has_progress,
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum BinaryState {
    Success,
    Failure,
    Occurred,
}

fn latest_binary_state(
    events: &[&ProgressEvent],
    kind: HabitKind,
    allow_measurement: bool,
) -> Result<Option<BinaryState>, ResolutionError> {
    let mut latest = None;
    for event in events {
        if let Some(state) = binary_state(event, kind, allow_measurement)? {
            latest = Some(state);
        }
    }
    Ok(latest)
}

fn latest_binary_state_by_date(
    events: &[&ProgressEvent],
    kind: HabitKind,
    allow_measurement: bool,
) -> Result<BTreeMap<EffectiveDate, BinaryState>, ResolutionError> {
    let mut per_date = BTreeMap::new();
    for event in events {
        if let Some(state) = binary_state(event, kind, allow_measurement)? {
            per_date.insert(event.effective_date, state);
        }
    }
    Ok(per_date)
}

fn binary_state(
    event: &ProgressEvent,
    kind: HabitKind,
    allow_measurement: bool,
) -> Result<Option<BinaryState>, ResolutionError> {
    let state = match (kind, event.kind) {
        (HabitKind::Habit, ProgressEventKind::BinaryCompleted) => Some(BinaryState::Success),
        (HabitKind::Habit, ProgressEventKind::BinaryIncomplete) => Some(BinaryState::Failure),
        (HabitKind::AntiHabit, ProgressEventKind::AntiHabitSuccess) => Some(BinaryState::Success),
        (HabitKind::AntiHabit, ProgressEventKind::AntiHabitOccurred) => Some(BinaryState::Occurred),
        (
            _,
            ProgressEventKind::Excused
            | ProgressEventKind::ExcusalRevoked
            | ProgressEventKind::Retracted,
        ) => None,
        (
            _,
            ProgressEventKind::MeasurableAdded(_) | ProgressEventKind::MeasurableTotalCorrected(_),
        ) if allow_measurement => None,
        _ => return Err(ResolutionError::IncompatibleEvent(event.id)),
    };
    Ok(state)
}

fn count_states(states: &BTreeMap<EffectiveDate, BinaryState>, expected: BinaryState) -> u8 {
    u8::try_from(states.values().filter(|state| **state == expected).count()).unwrap_or(u8::MAX)
}

fn binary_reduction(
    state: ResolutionState,
    successes: u8,
    distinct_dates: usize,
    active_event_count: usize,
) -> ProgressReduction {
    ProgressReduction {
        state,
        resolved_total: Some(ScaledValue::from_scaled_units(
            i64::from(successes),
            crate::measurement::DecimalScale::ZERO,
        )),
        successful_binary_units: successes,
        distinct_progress_dates: u8::try_from(distinct_dates).unwrap_or(u8::MAX),
        active_event_count,
    }
}
