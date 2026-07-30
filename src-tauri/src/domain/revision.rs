//! Effective-dated habit, schedule, and target revision histories.

use crate::{
    audit::AuditActor,
    identity::{
        HabitId, HabitRevisionId, ScheduleRevisionId, TargetRevisionId, UnitDefinitionId,
        WorkspaceId,
    },
    measurement::{DecimalScale, MeasurementError, ScaledValue},
    schedule::ScheduleRevision,
    temporal::{EffectiveDate, EffectiveDateRange, UtcInstant},
};
use std::{collections::BTreeSet, error::Error, fmt};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RevisionError {
    EmptyHistory,
    MixedHabits,
    DuplicateEffectiveDate(EffectiveDate),
    OverlappingRanges,
    ScaleIncompatible(MeasurementError),
    UnitDefinitionRequired,
    NonPositiveTarget,
}

impl fmt::Display for RevisionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyHistory => formatter.write_str("revision history cannot be empty"),
            Self::MixedHabits => {
                formatter.write_str("one revision history cannot contain multiple habits")
            }
            Self::DuplicateEffectiveDate(date) => {
                write!(formatter, "multiple revisions become effective on {date}")
            }
            Self::OverlappingRanges => {
                formatter.write_str("effective-dated revision ranges overlap")
            }
            Self::ScaleIncompatible(error) => error.fmt(formatter),
            Self::UnitDefinitionRequired => {
                formatter.write_str("measurable target requires its matching unit definition")
            }
            Self::NonPositiveTarget => formatter.write_str("measurable target must be positive"),
        }
    }
}

impl Error for RevisionError {}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UnitScope {
    Global,
    Workspace(WorkspaceId),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UnitDimension {
    Count,
    Distance,
    Duration,
    Volume,
    Custom(Box<str>),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnitDefinition {
    pub id: UnitDefinitionId,
    pub scope: UnitScope,
    pub name: Box<str>,
    pub symbol: Box<str>,
    pub decimal_scale: DecimalScale,
    pub dimension: UnitDimension,
}

impl UnitDefinition {
    pub fn validate_value(&self, value: ScaledValue) -> Result<(), MeasurementError> {
        value.ensure_scale(self.decimal_scale)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TargetDefinition {
    Binary,
    Measurable {
        target: ScaledValue,
        unit_id: UnitDefinitionId,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TargetRevision {
    id: TargetRevisionId,
    habit_id: HabitId,
    definition: TargetDefinition,
    effective_range: EffectiveDateRange,
    recorded_at: UtcInstant,
}

impl TargetRevision {
    pub fn new(
        id: TargetRevisionId,
        habit_id: HabitId,
        definition: TargetDefinition,
        unit: Option<&UnitDefinition>,
        effective_range: EffectiveDateRange,
        recorded_at: UtcInstant,
    ) -> Result<Self, RevisionError> {
        if let TargetDefinition::Measurable { target, unit_id } = definition {
            if target.scaled_units() <= 0 {
                return Err(RevisionError::NonPositiveTarget);
            }
            let unit = unit
                .filter(|unit| unit.id == unit_id)
                .ok_or(RevisionError::UnitDefinitionRequired)?;
            unit.validate_value(target)
                .map_err(RevisionError::ScaleIncompatible)?;
        }

        Ok(Self {
            id,
            habit_id,
            definition,
            effective_range,
            recorded_at,
        })
    }

    pub const fn id(&self) -> TargetRevisionId {
        self.id
    }

    pub const fn habit_id(&self) -> HabitId {
        self.habit_id
    }

    pub const fn definition(&self) -> TargetDefinition {
        self.definition
    }

    pub const fn effective_range(&self) -> EffectiveDateRange {
        self.effective_range
    }

    pub const fn recorded_at(&self) -> UtcInstant {
        self.recorded_at
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum HabitField {
    Kind,
    TrackingMode,
    Name,
    Description,
    PrivateNotes,
    Icon,
    Color,
    Category,
    Parent,
    Schedule,
    Target,
    StartDate,
    EndDate,
    DisplayOrder,
    Lifecycle,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HabitRevision {
    pub id: HabitRevisionId,
    pub habit_id: HabitId,
    pub effective_from: EffectiveDate,
    pub recorded_at: UtcInstant,
    pub schedule_revision_id: ScheduleRevisionId,
    pub target_revision_id: TargetRevisionId,
    pub changed_fields: BTreeSet<HabitField>,
    pub actor: AuditActor,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HabitRevisionHistory {
    revisions: Vec<HabitRevision>,
}

impl HabitRevisionHistory {
    pub fn try_new(mut revisions: Vec<HabitRevision>) -> Result<Self, RevisionError> {
        if revisions.is_empty() {
            return Err(RevisionError::EmptyHistory);
        }
        let habit_id = revisions[0].habit_id;
        if revisions
            .iter()
            .any(|revision| revision.habit_id != habit_id)
        {
            return Err(RevisionError::MixedHabits);
        }

        revisions.sort_by_key(|revision| revision.effective_from);
        for pair in revisions.windows(2) {
            if pair[0].effective_from == pair[1].effective_from {
                return Err(RevisionError::DuplicateEffectiveDate(
                    pair[0].effective_from,
                ));
            }
        }

        Ok(Self { revisions })
    }

    pub fn effective_on(&self, date: EffectiveDate) -> Option<&HabitRevision> {
        self.revisions
            .iter()
            .rev()
            .find(|revision| revision.effective_from <= date)
    }

    pub fn revisions(&self) -> &[HabitRevision] {
        &self.revisions
    }
}

pub trait RangedRevision {
    fn habit_id(&self) -> HabitId;
    fn effective_range(&self) -> EffectiveDateRange;
}

impl RangedRevision for ScheduleRevision {
    fn habit_id(&self) -> HabitId {
        self.habit_id()
    }

    fn effective_range(&self) -> EffectiveDateRange {
        self.effective_range()
    }
}

impl RangedRevision for TargetRevision {
    fn habit_id(&self) -> HabitId {
        self.habit_id()
    }

    fn effective_range(&self) -> EffectiveDateRange {
        self.effective_range()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EffectiveRevisionHistory<T> {
    revisions: Vec<T>,
}

impl<T: RangedRevision> EffectiveRevisionHistory<T> {
    pub fn try_new(mut revisions: Vec<T>) -> Result<Self, RevisionError> {
        if revisions.is_empty() {
            return Err(RevisionError::EmptyHistory);
        }
        let habit_id = revisions[0].habit_id();
        if revisions
            .iter()
            .any(|revision| revision.habit_id() != habit_id)
        {
            return Err(RevisionError::MixedHabits);
        }

        revisions.sort_by_key(|revision| revision.effective_range().starts_on());
        if revisions.windows(2).any(|pair| {
            pair[0]
                .effective_range()
                .overlaps(pair[1].effective_range())
        }) {
            return Err(RevisionError::OverlappingRanges);
        }

        Ok(Self { revisions })
    }

    pub fn effective_on(&self, date: EffectiveDate) -> Option<&T> {
        self.revisions
            .iter()
            .find(|revision| revision.effective_range().contains(date))
    }

    pub fn revisions(&self) -> &[T] {
        &self.revisions
    }
}
