use forge_domain::{
    audit::{ActorKind, AuditActor, ChangeSource, EditAudit},
    habit::{Habit, HabitKind, NewHabit, ParentGraph, ParentNode, TrackingMode},
    identity::{
        ActorId, CategoryId, DeviceId, EditAuditId, HabitId, HabitRevisionId, OccurrenceId,
        OccurrenceResolutionId, ProgressEventId, ScheduleRevisionId, SyncOperationId,
        TargetRevisionId, UnitDefinitionId, WorkspaceId,
    },
    measurement::ScaledValue,
    occurrence_policy::generate_occurrence_drafts,
    progress::{ProgressEvent, ProgressEventKind, ResolutionState},
    resolution_policy::{reduce_progress_events, ProgressReduction},
    revision::{
        EffectiveRevisionHistory, HabitField, HabitRevision, TargetDefinition, TargetRevision,
        UnitDefinition, UnitDimension, UnitScope,
    },
    schedule::{Schedule, ScheduleRevision},
    statistics::{occurrence_standing, OccurrenceStanding},
    temporal::{DateInterval, EffectiveDate, EffectiveDateRange, TimeZoneId, UtcInstant, Weekday},
};
use std::{
    collections::BTreeSet,
    error::Error,
    fmt::{Display, Formatter},
    future::Future,
    pin::Pin,
    str::FromStr,
    sync::Arc,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreTrackingError {
    message: String,
}

impl CoreTrackingError {
    pub fn invalid(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    pub fn unavailable(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl Display for CoreTrackingError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl Error for CoreTrackingError {}

pub type CoreTrackingFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, CoreTrackingError>> + Send + 'a>>;

pub trait CoreRuntimePort: Send + Sync {
    fn now(&self) -> UtcInstant;
    fn local_date(&self, instant: UtcInstant, timezone: &TimeZoneId) -> EffectiveDate;
    fn next_uuid_v7(&self) -> String;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LocalContext {
    pub actor_id: ActorId,
    pub workspace_id: WorkspaceId,
    pub category_id: CategoryId,
    pub device_id: DeviceId,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LocalContextSeed {
    pub context: LocalContext,
    pub timezone: TimeZoneId,
    pub week_start: Weekday,
    pub created_at: UtcInstant,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CreateTarget {
    Binary,
    Measurable {
        target: ScaledValue,
        unit_name: Box<str>,
        unit_symbol: Box<str>,
        unit_dimension: UnitDimension,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CreateHabitIntent {
    pub kind: HabitKind,
    pub tracking_mode: TrackingMode,
    pub name: Box<str>,
    pub description: Box<str>,
    pub private_notes: Box<str>,
    pub icon: Box<str>,
    pub color: Box<str>,
    pub parent_id: Option<HabitId>,
    pub schedule: Schedule,
    pub timezone: TimeZoneId,
    pub week_start: Weekday,
    pub target: CreateTarget,
    pub start_date: EffectiveDate,
    pub end_date: Option<EffectiveDate>,
}

#[derive(Clone, Debug)]
pub struct PreparedHabitAggregate {
    pub habit: Habit,
    pub schedule_revision: ScheduleRevision,
    pub target_revision: TargetRevision,
    pub unit: Option<UnitDefinition>,
    pub habit_revision: HabitRevision,
    pub schedule_operation_id: String,
    pub target_operation_id: String,
    pub habit_operation_id: String,
    pub device_id: DeviceId,
}

#[derive(Clone, Debug)]
pub struct HabitGenerationAggregate {
    pub habit: Habit,
    pub schedules: EffectiveRevisionHistory<ScheduleRevision>,
    pub targets: EffectiveRevisionHistory<TargetRevision>,
}

#[derive(Clone, Debug)]
pub struct PersistedOccurrence {
    pub habit_name: Box<str>,
    pub habit_kind: HabitKind,
    pub tracking_mode: TrackingMode,
    pub occurrence: forge_domain::progress::Occurrence,
    pub events: Vec<ProgressEvent>,
    pub resolution_id: Option<OccurrenceResolutionId>,
    pub projection_revision: u64,
    pub unit_symbol: Option<Box<str>>,
}

#[derive(Clone, Debug)]
pub struct ProgressProjectionWrite {
    pub event: ProgressEvent,
    pub operation_id: SyncOperationId,
    pub reduction: ProgressReduction,
    pub resolution_id: OccurrenceResolutionId,
    pub calculated_revision: u64,
    pub calculated_at: UtcInstant,
    pub audit: Option<EditAudit>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EventCommit {
    pub duplicate: bool,
}

pub trait CoreTrackingPort: Send + Sync {
    fn ensure_local_context<'a>(
        &'a self,
        seed: &'a LocalContextSeed,
    ) -> CoreTrackingFuture<'a, LocalContext>;

    fn load_parent_nodes(
        &self,
        workspace_id: WorkspaceId,
    ) -> CoreTrackingFuture<'_, Vec<ParentNode>>;

    fn create_habit(&self, aggregate: PreparedHabitAggregate) -> CoreTrackingFuture<'_, HabitId>;

    fn load_generation_aggregates(
        &self,
        inspected_dates: DateInterval,
    ) -> CoreTrackingFuture<'_, Vec<HabitGenerationAggregate>>;

    fn store_occurrences(
        &self,
        occurrences: Vec<forge_domain::progress::Occurrence>,
        device_id: DeviceId,
    ) -> CoreTrackingFuture<'_, ()>;

    fn load_open_occurrences(
        &self,
        as_of: UtcInstant,
    ) -> CoreTrackingFuture<'_, Vec<PersistedOccurrence>>;

    fn load_occurrence(
        &self,
        occurrence_id: OccurrenceId,
    ) -> CoreTrackingFuture<'_, PersistedOccurrence>;

    fn commit_progress(
        &self,
        write: ProgressProjectionWrite,
    ) -> CoreTrackingFuture<'_, EventCommit>;
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OccurrenceSummary {
    pub occurrence_id: OccurrenceId,
    pub habit_id: HabitId,
    pub habit_name: Box<str>,
    pub habit_kind: HabitKind,
    pub tracking_mode: TrackingMode,
    pub effective_local_date: EffectiveDate,
    pub window_starts_at: UtcInstant,
    pub window_ends_at: UtcInstant,
    pub state: ResolutionState,
    pub standing: OccurrenceStanding,
    pub resolved_total: Option<ScaledValue>,
    pub required_total: Option<ScaledValue>,
    pub successful_binary_units: u8,
    pub required_binary_units: Option<u8>,
    pub unit_symbol: Option<Box<str>>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ProgressIntent {
    pub occurrence_id: OccurrenceId,
    pub operation_id: SyncOperationId,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MeasurableProgressIntent {
    pub occurrence_id: OccurrenceId,
    pub operation_id: SyncOperationId,
    pub amount: ScaledValue,
}

#[derive(Clone)]
pub struct CoreTrackingService {
    repository: Arc<dyn CoreTrackingPort>,
    runtime: Arc<dyn CoreRuntimePort>,
}

impl CoreTrackingService {
    pub fn new(
        repository: impl CoreTrackingPort + 'static,
        runtime: impl CoreRuntimePort + 'static,
    ) -> Self {
        Self {
            repository: Arc::new(repository),
            runtime: Arc::new(runtime),
        }
    }

    pub async fn create_habit(
        &self,
        intent: CreateHabitIntent,
    ) -> Result<HabitId, CoreTrackingError> {
        validate_target_matches_tracking(intent.tracking_mode, &intent.target)?;

        let now = self.runtime.now();
        let seed = LocalContextSeed {
            context: LocalContext {
                actor_id: self.next_id()?,
                workspace_id: self.next_id()?,
                category_id: self.next_id()?,
                device_id: self.next_id()?,
            },
            timezone: intent.timezone.clone(),
            week_start: intent.week_start,
            created_at: now,
        };
        let context = self.repository.ensure_local_context(&seed).await?;
        let habit_id = self.next_id()?;

        let mut parent_nodes = self
            .repository
            .load_parent_nodes(context.workspace_id)
            .await?;
        parent_nodes.push(ParentNode {
            habit_id,
            workspace_id: context.workspace_id,
            parent_id: intent.parent_id,
        });
        ParentGraph::try_new(parent_nodes)
            .map_err(|error| CoreTrackingError::invalid(error.to_string()))?;

        let habit = Habit::new(NewHabit {
            id: habit_id,
            workspace_id: context.workspace_id,
            category_id: context.category_id,
            parent_id: intent.parent_id,
            kind: intent.kind,
            tracking_mode: intent.tracking_mode,
            name: intent.name,
            description: intent.description,
            private_notes: intent.private_notes,
            icon: intent.icon,
            color: intent.color,
            start_date: intent.start_date,
            end_date: intent.end_date,
            display_order: 0,
            created_at: now,
        })
        .map_err(|error| CoreTrackingError::invalid(error.to_string()))?;

        let schedule_revision = ScheduleRevision::new(
            self.next_id::<ScheduleRevisionId>()?,
            habit_id,
            intent.schedule,
            intent.timezone,
            intent.week_start,
            EffectiveDateRange::new(intent.start_date, effective_end_exclusive(intent.end_date)?)
                .map_err(|error| CoreTrackingError::invalid(error.to_string()))?,
            now,
        );

        let (unit, target_definition) = match intent.target {
            CreateTarget::Binary => (None, TargetDefinition::Binary),
            CreateTarget::Measurable {
                target,
                unit_name,
                unit_symbol,
                unit_dimension,
            } => {
                let unit = UnitDefinition {
                    id: self.next_id::<UnitDefinitionId>()?,
                    scope: UnitScope::Workspace(context.workspace_id),
                    name: unit_name,
                    symbol: unit_symbol,
                    decimal_scale: target.scale(),
                    dimension: unit_dimension,
                };
                let definition = TargetDefinition::Measurable {
                    target,
                    unit_id: unit.id,
                };
                (Some(unit), definition)
            }
        };

        let target_revision = TargetRevision::new(
            self.next_id::<TargetRevisionId>()?,
            habit_id,
            target_definition,
            unit.as_ref(),
            EffectiveDateRange::new(intent.start_date, effective_end_exclusive(intent.end_date)?)
                .map_err(|error| CoreTrackingError::invalid(error.to_string()))?,
            now,
        )
        .map_err(|error| CoreTrackingError::invalid(error.to_string()))?;

        let actor = AuditActor {
            actor_id: context.actor_id,
            kind: ActorKind::User,
        };
        let habit_revision = HabitRevision {
            id: self.next_id::<HabitRevisionId>()?,
            habit_id,
            effective_from: intent.start_date,
            recorded_at: now,
            schedule_revision_id: schedule_revision.id(),
            target_revision_id: target_revision.id(),
            changed_fields: all_initial_habit_fields(),
            actor,
        };

        self.repository
            .create_habit(PreparedHabitAggregate {
                habit,
                schedule_revision,
                target_revision,
                unit,
                habit_revision,
                schedule_operation_id: self.runtime.next_uuid_v7(),
                target_operation_id: self.runtime.next_uuid_v7(),
                habit_operation_id: self.runtime.next_uuid_v7(),
                device_id: context.device_id,
            })
            .await
    }

    pub async fn list_current_due_open_occurrences(
        &self,
        profile_timezone: &TimeZoneId,
        week_start: Weekday,
    ) -> Result<Vec<OccurrenceSummary>, CoreTrackingError> {
        let now = self.runtime.now();
        let local_date = self.runtime.local_date(now, profile_timezone);
        let inspected_dates = DateInterval::new(
            local_date
                .checked_sub_days(1)
                .map_err(|error| CoreTrackingError::invalid(error.to_string()))?,
            local_date
                .checked_add_days(2)
                .map_err(|error| CoreTrackingError::invalid(error.to_string()))?,
        )
        .map_err(|error| CoreTrackingError::invalid(error.to_string()))?;

        let seed = LocalContextSeed {
            context: LocalContext {
                actor_id: self.next_id()?,
                workspace_id: self.next_id()?,
                category_id: self.next_id()?,
                device_id: self.next_id()?,
            },
            timezone: profile_timezone.clone(),
            week_start,
            created_at: now,
        };
        let context = self.repository.ensure_local_context(&seed).await?;
        let aggregates = self
            .repository
            .load_generation_aggregates(inspected_dates)
            .await?;
        let mut materialized = Vec::new();
        for aggregate in aggregates {
            let drafts = generate_occurrence_drafts(
                &aggregate.habit,
                &aggregate.schedules,
                &aggregate.targets,
                inspected_dates,
            )
            .map_err(|error| CoreTrackingError::invalid(error.to_string()))?;
            for draft in drafts {
                materialized.push(
                    draft
                        .materialize(self.next_id::<OccurrenceId>()?, now)
                        .map_err(|error| CoreTrackingError::invalid(error.to_string()))?,
                );
            }
        }
        self.repository
            .store_occurrences(materialized, context.device_id)
            .await?;

        let records = self.repository.load_open_occurrences(now).await?;
        records
            .into_iter()
            .map(|record| summarize(record, now))
            .collect()
    }

    pub async fn record_binary_resolution(
        &self,
        intent: ProgressIntent,
        completed: bool,
    ) -> Result<EventCommit, CoreTrackingError> {
        let kind = if completed {
            ProgressEventKind::BinaryCompleted
        } else {
            ProgressEventKind::BinaryIncomplete
        };
        self.record_progress(intent, kind, false).await
    }

    pub async fn record_anti_habit_success(
        &self,
        intent: ProgressIntent,
    ) -> Result<EventCommit, CoreTrackingError> {
        self.record_progress(intent, ProgressEventKind::AntiHabitSuccess, false)
            .await
    }

    pub async fn record_anti_habit_occurrence(
        &self,
        intent: ProgressIntent,
    ) -> Result<EventCommit, CoreTrackingError> {
        self.record_progress(intent, ProgressEventKind::AntiHabitOccurred, false)
            .await
    }

    pub async fn add_measurable_progress(
        &self,
        intent: MeasurableProgressIntent,
    ) -> Result<EventCommit, CoreTrackingError> {
        self.record_progress(
            ProgressIntent {
                occurrence_id: intent.occurrence_id,
                operation_id: intent.operation_id,
            },
            ProgressEventKind::MeasurableAdded(intent.amount),
            false,
        )
        .await
    }

    pub async fn correct_measurable_total(
        &self,
        intent: MeasurableProgressIntent,
    ) -> Result<EventCommit, CoreTrackingError> {
        self.record_progress(
            ProgressIntent {
                occurrence_id: intent.occurrence_id,
                operation_id: intent.operation_id,
            },
            ProgressEventKind::MeasurableTotalCorrected(intent.amount),
            true,
        )
        .await
    }

    pub async fn excuse_occurrence(
        &self,
        intent: ProgressIntent,
    ) -> Result<EventCommit, CoreTrackingError> {
        self.record_progress(intent, ProgressEventKind::Excused, true)
            .await
    }

    async fn record_progress(
        &self,
        intent: ProgressIntent,
        event_kind: ProgressEventKind,
        requires_edit_audit: bool,
    ) -> Result<EventCommit, CoreTrackingError> {
        let now = self.runtime.now();
        let record = self
            .repository
            .load_occurrence(intent.occurrence_id)
            .await?;
        let context_seed = LocalContextSeed {
            context: LocalContext {
                actor_id: self.next_id()?,
                workspace_id: self.next_id()?,
                category_id: self.next_id()?,
                device_id: self.next_id()?,
            },
            timezone: record.occurrence.schedule_timezone.clone(),
            week_start: Weekday::Monday,
            created_at: now,
        };
        let context = self.repository.ensure_local_context(&context_seed).await?;
        let effective_date = self
            .runtime
            .local_date(now, &record.occurrence.schedule_timezone);
        let event = ProgressEvent {
            id: self.next_id::<ProgressEventId>()?,
            occurrence_id: record.occurrence.id,
            habit_id: record.occurrence.habit_id,
            kind: event_kind,
            effective_date,
            recorded_at: now,
            actor: AuditActor {
                actor_id: context.actor_id,
                kind: ActorKind::User,
            },
            device_id: context.device_id,
            source: ChangeSource::TodayDashboard,
            note_id: None,
            supersedes_id: None,
            sync_operation_id: Some(intent.operation_id),
        };
        let mut events = record.events;
        events.push(event.clone());

        // Appendix A.1 reduction is the sole source of resolution state.
        let reduction = reduce_progress_events(
            &record.occurrence,
            record.habit_kind,
            record.tracking_mode,
            &events,
        )
        .map_err(|error| CoreTrackingError::invalid(error.to_string()))?;
        let resolution_id = match record.resolution_id {
            Some(id) => id,
            None => self.next_id::<OccurrenceResolutionId>()?,
        };
        let audit = if requires_edit_audit {
            Some(EditAudit {
                id: self.next_id::<EditAuditId>()?,
                entity: forge_domain::audit::AuditedEntity::ProgressEvent(event.id),
                actor: event.actor,
                before_hash: None,
                after_hash: Some(format!("{:?}", reduction.state).into_boxed_str()),
                reason: Some(progress_audit_reason(event.kind).into()),
                effective_date,
                recorded_at: now,
            })
        } else {
            None
        };

        self.repository
            .commit_progress(ProgressProjectionWrite {
                event,
                operation_id: intent.operation_id,
                reduction,
                resolution_id,
                calculated_revision: record.projection_revision.saturating_add(1),
                calculated_at: now,
                audit,
            })
            .await
    }

    fn next_id<T>(&self) -> Result<T, CoreTrackingError>
    where
        T: FromStr,
        T::Err: Display,
    {
        self.runtime
            .next_uuid_v7()
            .parse()
            .map_err(|error: T::Err| CoreTrackingError::unavailable(error.to_string()))
    }
}

fn validate_target_matches_tracking(
    tracking_mode: TrackingMode,
    target: &CreateTarget,
) -> Result<(), CoreTrackingError> {
    let matches = matches!(
        (tracking_mode, target),
        (TrackingMode::Binary, CreateTarget::Binary)
            | (TrackingMode::Measurable, CreateTarget::Measurable { .. })
    );
    if matches {
        Ok(())
    } else {
        Err(CoreTrackingError::invalid(
            "tracking mode and target definition must match",
        ))
    }
}

fn all_initial_habit_fields() -> BTreeSet<HabitField> {
    [
        HabitField::Kind,
        HabitField::TrackingMode,
        HabitField::Name,
        HabitField::Description,
        HabitField::PrivateNotes,
        HabitField::Icon,
        HabitField::Color,
        HabitField::Category,
        HabitField::Parent,
        HabitField::Schedule,
        HabitField::Target,
        HabitField::StartDate,
        HabitField::EndDate,
        HabitField::DisplayOrder,
    ]
    .into_iter()
    .collect()
}

fn summarize(
    record: PersistedOccurrence,
    as_of: UtcInstant,
) -> Result<OccurrenceSummary, CoreTrackingError> {
    let reduction = reduce_progress_events(
        &record.occurrence,
        record.habit_kind,
        record.tracking_mode,
        &record.events,
    )
    .map_err(|error| CoreTrackingError::invalid(error.to_string()))?;
    let standing = occurrence_standing(&record.occurrence, &reduction, as_of);
    let (required_total, required_binary_units) = match record.occurrence.required_amount {
        forge_domain::progress::RequiredAmount::BinaryUnits(units) => (None, Some(units)),
        forge_domain::progress::RequiredAmount::Measurable(value) => (Some(value), None),
    };

    Ok(OccurrenceSummary {
        occurrence_id: record.occurrence.id,
        habit_id: record.occurrence.habit_id,
        habit_name: record.habit_name,
        habit_kind: record.habit_kind,
        tracking_mode: record.tracking_mode,
        effective_local_date: record.occurrence.effective_local_date,
        window_starts_at: record.occurrence.window.starts_at(),
        window_ends_at: record.occurrence.window.ends_at(),
        state: reduction.state,
        standing,
        resolved_total: reduction.resolved_total,
        required_total,
        successful_binary_units: reduction.successful_binary_units,
        required_binary_units,
        unit_symbol: record.unit_symbol,
    })
}

fn progress_audit_reason(kind: ProgressEventKind) -> &'static str {
    match kind {
        ProgressEventKind::MeasurableTotalCorrected(_) => "measurable total correction",
        ProgressEventKind::Excused => "occurrence excusal",
        _ => "progress edit",
    }
}

fn effective_end_exclusive(
    inclusive_end: Option<EffectiveDate>,
) -> Result<Option<EffectiveDate>, CoreTrackingError> {
    inclusive_end
        .map(|date| {
            date.checked_add_days(1)
                .map_err(|error| CoreTrackingError::invalid(error.to_string()))
        })
        .transpose()
}
