//! Audit identity and provenance carried by canonical domain changes.

use crate::{
    identity::{
        ActorId, CategoryId, EditAuditId, HabitId, OccurrenceId, ProgressEventId,
        ScheduleRevisionId, TargetRevisionId, UnitDefinitionId, WorkspaceId,
    },
    temporal::{EffectiveDate, UtcInstant},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ActorKind {
    User,
    Manager,
    System,
    Import,
    Sync,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AuditActor {
    pub actor_id: ActorId,
    pub kind: ActorKind,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChangeSource {
    TodayDashboard,
    HabitDetail,
    QuickLog,
    HistoryEditor,
    Import,
    Sync,
    System,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AuditedEntity {
    Workspace(WorkspaceId),
    Category(CategoryId),
    Habit(HabitId),
    ScheduleRevision(ScheduleRevisionId),
    TargetRevision(TargetRevisionId),
    UnitDefinition(UnitDefinitionId),
    Occurrence(OccurrenceId),
    ProgressEvent(ProgressEventId),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EditAudit {
    pub id: EditAuditId,
    pub entity: AuditedEntity,
    pub actor: AuditActor,
    pub before_hash: Option<Box<str>>,
    pub after_hash: Option<Box<str>>,
    pub reason: Option<Box<str>>,
    pub effective_date: EffectiveDate,
    pub recorded_at: UtcInstant,
}
