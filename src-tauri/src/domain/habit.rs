//! Habit identity, hierarchy, and effective lifecycle rules.

use crate::{
    identity::{CategoryId, HabitId, WorkspaceId},
    temporal::{EffectiveDate, UtcInstant},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt,
};

pub const MAX_PARENT_LEVELS: usize = 3;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HabitKind {
    Habit,
    AntiHabit,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TrackingMode {
    Binary,
    Measurable,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LifecycleAction {
    Archived,
    Restored,
    Tombstoned,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HabitLifecycleEvent {
    pub action: LifecycleAction,
    pub effective_date: EffectiveDate,
    pub recorded_at: UtcInstant,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HabitLifecycle {
    Active,
    Archived,
    Tombstoned,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DestructiveDeleteConfirmation {
    _confirmed: (),
}

impl DestructiveDeleteConfirmation {
    pub const fn confirmed() -> Self {
        Self { _confirmed: () }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ParentNode {
    pub habit_id: HabitId,
    pub workspace_id: WorkspaceId,
    pub parent_id: Option<HabitId>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ParentValidationError {
    DuplicateHabit(HabitId),
    HabitMissing(HabitId),
    ParentMissing(HabitId),
    WorkspaceMismatch {
        child_id: HabitId,
        parent_id: HabitId,
    },
    CycleDetected(HabitId),
    MaximumDepthExceeded {
        habit_id: HabitId,
        depth: usize,
    },
    RelationMismatch(HabitId),
}

impl fmt::Display for ParentValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateHabit(id) => write!(formatter, "habit {id} appears more than once"),
            Self::HabitMissing(id) => write!(formatter, "habit {id} is absent from the graph"),
            Self::ParentMissing(id) => write!(formatter, "parent habit {id} is absent"),
            Self::WorkspaceMismatch {
                child_id,
                parent_id,
            } => write!(
                formatter,
                "habit {child_id} and parent {parent_id} are in different workspaces"
            ),
            Self::CycleDetected(id) => write!(formatter, "parent cycle detected at habit {id}"),
            Self::MaximumDepthExceeded { habit_id, depth } => write!(
                formatter,
                "habit {habit_id} would be at level {depth}; maximum is {MAX_PARENT_LEVELS}"
            ),
            Self::RelationMismatch(id) => {
                write!(
                    formatter,
                    "validated parent relation does not match habit {id}"
                )
            }
        }
    }
}

impl Error for ParentValidationError {}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParentGraph {
    nodes: BTreeMap<HabitId, ParentNode>,
}

impl ParentGraph {
    pub fn try_new(
        nodes: impl IntoIterator<Item = ParentNode>,
    ) -> Result<Self, ParentValidationError> {
        let mut indexed = BTreeMap::new();
        for node in nodes {
            let id = node.habit_id;
            if indexed.insert(id, node).is_some() {
                return Err(ParentValidationError::DuplicateHabit(id));
            }
        }

        let graph = Self { nodes: indexed };
        graph.validate()?;
        Ok(graph)
    }

    pub fn with_assignment(
        &self,
        habit_id: HabitId,
        parent_id: Option<HabitId>,
    ) -> Result<Self, ParentValidationError> {
        let mut nodes = self.nodes.clone();
        let node = nodes
            .get_mut(&habit_id)
            .ok_or(ParentValidationError::HabitMissing(habit_id))?;
        node.parent_id = parent_id;
        Self::try_new(nodes.into_values())
    }

    pub fn validates_relation(&self, habit: &Habit) -> Result<(), ParentValidationError> {
        let node = self
            .nodes
            .get(&habit.id)
            .ok_or(ParentValidationError::HabitMissing(habit.id))?;
        if node.workspace_id != habit.workspace_id || node.parent_id != habit.parent_id {
            return Err(ParentValidationError::RelationMismatch(habit.id));
        }
        Ok(())
    }

    fn validate(&self) -> Result<(), ParentValidationError> {
        for node in self.nodes.values() {
            if let Some(parent_id) = node.parent_id {
                let parent = self
                    .nodes
                    .get(&parent_id)
                    .ok_or(ParentValidationError::ParentMissing(parent_id))?;
                if parent.workspace_id != node.workspace_id {
                    return Err(ParentValidationError::WorkspaceMismatch {
                        child_id: node.habit_id,
                        parent_id,
                    });
                }
            }

            let mut seen = BTreeSet::from([node.habit_id]);
            let mut current = node;
            let mut depth = 1;
            while let Some(parent_id) = current.parent_id {
                if !seen.insert(parent_id) {
                    return Err(ParentValidationError::CycleDetected(parent_id));
                }
                depth += 1;
                if depth > MAX_PARENT_LEVELS {
                    return Err(ParentValidationError::MaximumDepthExceeded {
                        habit_id: node.habit_id,
                        depth,
                    });
                }
                current = self
                    .nodes
                    .get(&parent_id)
                    .ok_or(ParentValidationError::ParentMissing(parent_id))?;
            }
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum HabitError {
    EndBeforeStart,
    AlreadyArchived,
    AlreadyActive,
    Tombstoned,
    Parent(ParentValidationError),
}

impl fmt::Display for HabitError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EndBeforeStart => formatter.write_str("habit end date precedes its start date"),
            Self::AlreadyArchived => formatter.write_str("habit is already archived"),
            Self::AlreadyActive => formatter.write_str("habit is already active"),
            Self::Tombstoned => {
                formatter.write_str("tombstoned habit accepts no mutation except restoration")
            }
            Self::Parent(error) => error.fmt(formatter),
        }
    }
}

impl Error for HabitError {}

impl From<ParentValidationError> for HabitError {
    fn from(value: ParentValidationError) -> Self {
        Self::Parent(value)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Habit {
    id: HabitId,
    workspace_id: WorkspaceId,
    category_id: CategoryId,
    parent_id: Option<HabitId>,
    kind: HabitKind,
    tracking_mode: TrackingMode,
    name: Box<str>,
    description: Box<str>,
    private_notes: Box<str>,
    icon: Box<str>,
    color: Box<str>,
    start_date: EffectiveDate,
    end_date: Option<EffectiveDate>,
    display_order: i64,
    created_at: UtcInstant,
    lifecycle_events: Vec<HabitLifecycleEvent>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NewHabit {
    pub id: HabitId,
    pub workspace_id: WorkspaceId,
    pub category_id: CategoryId,
    pub parent_id: Option<HabitId>,
    pub kind: HabitKind,
    pub tracking_mode: TrackingMode,
    pub name: Box<str>,
    pub description: Box<str>,
    pub private_notes: Box<str>,
    pub icon: Box<str>,
    pub color: Box<str>,
    pub start_date: EffectiveDate,
    pub end_date: Option<EffectiveDate>,
    pub display_order: i64,
    pub created_at: UtcInstant,
}

impl Habit {
    pub fn new(input: NewHabit) -> Result<Self, HabitError> {
        if input.end_date.is_some_and(|date| date < input.start_date) {
            return Err(HabitError::EndBeforeStart);
        }
        Ok(Self {
            id: input.id,
            workspace_id: input.workspace_id,
            category_id: input.category_id,
            parent_id: input.parent_id,
            kind: input.kind,
            tracking_mode: input.tracking_mode,
            name: input.name,
            description: input.description,
            private_notes: input.private_notes,
            icon: input.icon,
            color: input.color,
            start_date: input.start_date,
            end_date: input.end_date,
            display_order: input.display_order,
            created_at: input.created_at,
            lifecycle_events: Vec::new(),
        })
    }

    pub const fn id(&self) -> HabitId {
        self.id
    }

    pub const fn workspace_id(&self) -> WorkspaceId {
        self.workspace_id
    }

    pub const fn category_id(&self) -> CategoryId {
        self.category_id
    }

    pub const fn parent_id(&self) -> Option<HabitId> {
        self.parent_id
    }

    pub const fn kind(&self) -> HabitKind {
        self.kind
    }

    pub const fn tracking_mode(&self) -> TrackingMode {
        self.tracking_mode
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn private_notes(&self) -> &str {
        &self.private_notes
    }

    pub fn icon(&self) -> &str {
        &self.icon
    }

    pub fn color(&self) -> &str {
        &self.color
    }

    pub const fn start_date(&self) -> EffectiveDate {
        self.start_date
    }

    pub const fn end_date(&self) -> Option<EffectiveDate> {
        self.end_date
    }

    pub const fn display_order(&self) -> i64 {
        self.display_order
    }

    pub const fn created_at(&self) -> UtcInstant {
        self.created_at
    }

    pub fn lifecycle_events(&self) -> &[HabitLifecycleEvent] {
        &self.lifecycle_events
    }

    pub fn lifecycle(&self) -> HabitLifecycle {
        self.lifecycle_events
            .last()
            .map_or(HabitLifecycle::Active, |event| match event.action {
                LifecycleAction::Archived => HabitLifecycle::Archived,
                LifecycleAction::Restored => HabitLifecycle::Active,
                LifecycleAction::Tombstoned => HabitLifecycle::Tombstoned,
            })
    }

    pub fn is_obligation_active_on(&self, date: EffectiveDate) -> bool {
        if date < self.start_date || self.end_date.is_some_and(|end| date > end) {
            return false;
        }

        let lifecycle = self
            .lifecycle_events
            .iter()
            .filter(|event| event.effective_date <= date)
            .max_by_key(|event| (event.effective_date, event.recorded_at))
            .map_or(HabitLifecycle::Active, |event| match event.action {
                LifecycleAction::Archived => HabitLifecycle::Archived,
                LifecycleAction::Restored => HabitLifecycle::Active,
                LifecycleAction::Tombstoned => HabitLifecycle::Tombstoned,
            });
        lifecycle == HabitLifecycle::Active
    }

    pub fn archive(
        &mut self,
        effective_date: EffectiveDate,
        recorded_at: UtcInstant,
    ) -> Result<(), HabitError> {
        match self.lifecycle() {
            HabitLifecycle::Active => {
                self.lifecycle_events.push(HabitLifecycleEvent {
                    action: LifecycleAction::Archived,
                    effective_date,
                    recorded_at,
                });
                Ok(())
            }
            HabitLifecycle::Archived => Err(HabitError::AlreadyArchived),
            HabitLifecycle::Tombstoned => Err(HabitError::Tombstoned),
        }
    }

    pub fn restore(
        &mut self,
        effective_date: EffectiveDate,
        recorded_at: UtcInstant,
        parent_graph: &ParentGraph,
    ) -> Result<(), HabitError> {
        if self.lifecycle() == HabitLifecycle::Active {
            return Err(HabitError::AlreadyActive);
        }
        parent_graph.validates_relation(self)?;
        self.lifecycle_events.push(HabitLifecycleEvent {
            action: LifecycleAction::Restored,
            effective_date,
            recorded_at,
        });
        Ok(())
    }

    pub fn tombstone(
        &mut self,
        effective_date: EffectiveDate,
        recorded_at: UtcInstant,
        _confirmation: DestructiveDeleteConfirmation,
    ) -> Result<(), HabitError> {
        if self.lifecycle() == HabitLifecycle::Tombstoned {
            return Err(HabitError::Tombstoned);
        }
        self.lifecycle_events.push(HabitLifecycleEvent {
            action: LifecycleAction::Tombstoned,
            effective_date,
            recorded_at,
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(value: &str) -> HabitId {
        HabitId::parse(value).unwrap()
    }

    fn workspace(value: &str) -> WorkspaceId {
        WorkspaceId::parse(value).unwrap()
    }

    #[test]
    fn graph_rejects_cycles_and_more_than_three_levels() {
        let workspace_id = workspace("01890f3e-8b9a-7cc2-98c2-1f1f8d66c100");
        let root = id("01890f3e-8b9a-7cc2-98c2-1f1f8d66c101");
        let child = id("01890f3e-8b9a-7cc2-98c2-1f1f8d66c102");
        let grandchild = id("01890f3e-8b9a-7cc2-98c2-1f1f8d66c103");
        let fourth = id("01890f3e-8b9a-7cc2-98c2-1f1f8d66c104");

        let three_levels = ParentGraph::try_new([
            ParentNode {
                habit_id: root,
                workspace_id,
                parent_id: None,
            },
            ParentNode {
                habit_id: child,
                workspace_id,
                parent_id: Some(root),
            },
            ParentNode {
                habit_id: grandchild,
                workspace_id,
                parent_id: Some(child),
            },
        ])
        .expect("three levels are valid");

        assert!(matches!(
            three_levels.with_assignment(root, Some(grandchild)),
            Err(ParentValidationError::CycleDetected(_))
        ));
        assert!(matches!(
            ParentGraph::try_new([
                ParentNode {
                    habit_id: root,
                    workspace_id,
                    parent_id: None
                },
                ParentNode {
                    habit_id: child,
                    workspace_id,
                    parent_id: Some(root)
                },
                ParentNode {
                    habit_id: grandchild,
                    workspace_id,
                    parent_id: Some(child)
                },
                ParentNode {
                    habit_id: fourth,
                    workspace_id,
                    parent_id: Some(grandchild)
                },
            ]),
            Err(ParentValidationError::MaximumDepthExceeded { .. })
        ));
    }
}
