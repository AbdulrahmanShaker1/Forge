use forge_domain::{
    audit::{ActorKind, AuditActor},
    habit::{
        DestructiveDeleteConfirmation, Habit, HabitError, HabitKind, HabitLifecycle, NewHabit,
        ParentGraph, ParentNode, TrackingMode,
    },
    identity::{
        ActorId, CategoryId, HabitId, ScheduleRevisionId, TargetRevisionId, UnitDefinitionId,
        WorkspaceId,
    },
    measurement::{DecimalScale, ScaledValue},
    revision::{
        EffectiveRevisionHistory, RevisionError, TargetDefinition, TargetRevision, UnitDefinition,
        UnitDimension, UnitScope,
    },
    schedule::{Schedule, ScheduleRevision},
    temporal::{EffectiveDateRange, TimeZoneId, UtcInstant, Weekday},
};

fn instant(value: &str) -> UtcInstant {
    UtcInstant::parse_rfc3339(value).unwrap()
}

fn date(value: &str) -> forge_domain::temporal::EffectiveDate {
    value.parse().unwrap()
}

fn habit_id(suffix: u16) -> HabitId {
    HabitId::parse(&format!("01890f3e-8b9a-7cc2-98c2-1f1f8d66{suffix:04x}")).unwrap()
}

fn workspace_id() -> WorkspaceId {
    WorkspaceId::parse("01890f3e-8b9a-7cc2-98c2-1f1f8d661001").unwrap()
}

fn category_id() -> CategoryId {
    CategoryId::parse("01890f3e-8b9a-7cc2-98c2-1f1f8d661002").unwrap()
}

fn actor() -> AuditActor {
    AuditActor {
        actor_id: ActorId::parse("01890f3e-8b9a-7cc2-98c2-1f1f8d661003").unwrap(),
        kind: ActorKind::User,
    }
}

fn habit(id: HabitId, parent_id: Option<HabitId>) -> Habit {
    Habit::new(NewHabit {
        id,
        workspace_id: workspace_id(),
        category_id: category_id(),
        parent_id,
        kind: HabitKind::Habit,
        tracking_mode: TrackingMode::Binary,
        name: "Read".into(),
        description: "".into(),
        private_notes: "".into(),
        icon: "book".into(),
        color: "accent".into(),
        start_date: date("2026-01-01"),
        end_date: None,
        display_order: 0,
        created_at: instant("2026-01-01T08:00:00Z"),
    })
    .unwrap()
}

#[test]
fn effective_dated_schedule_changes_preserve_prior_obligations() {
    let habit_id = habit_id(0x101);
    let old_id = ScheduleRevisionId::parse("01890f3e-8b9a-7cc2-98c2-1f1f8d661102").unwrap();
    let new_id = ScheduleRevisionId::parse("01890f3e-8b9a-7cc2-98c2-1f1f8d661103").unwrap();
    let old = ScheduleRevision::new(
        old_id,
        habit_id,
        Schedule::Daily,
        TimeZoneId::parse("Africa/Cairo").unwrap(),
        Weekday::Saturday,
        EffectiveDateRange::new(date("2026-01-01"), Some(date("2026-02-01"))).unwrap(),
        instant("2026-01-01T08:00:00Z"),
    );
    let new = ScheduleRevision::new(
        new_id,
        habit_id,
        Schedule::Weekly,
        TimeZoneId::parse("Europe/Berlin").unwrap(),
        Weekday::Monday,
        EffectiveDateRange::new(date("2026-02-01"), None).unwrap(),
        instant("2026-01-20T08:00:00Z"),
    );
    let history = EffectiveRevisionHistory::try_new(vec![new, old]).unwrap();

    assert_eq!(
        history.effective_on(date("2026-01-31")).unwrap().id(),
        old_id
    );
    assert_eq!(
        history.effective_on(date("2026-02-01")).unwrap().id(),
        new_id
    );
    assert_eq!(
        history
            .effective_on(date("2026-01-31"))
            .unwrap()
            .timezone()
            .as_str(),
        "Africa/Cairo"
    );
}

#[test]
fn overlapping_revisions_are_rejected() {
    let habit_id = habit_id(0x201);
    let revision = |id: &str, from: &str, to: Option<&str>| {
        ScheduleRevision::new(
            ScheduleRevisionId::parse(id).unwrap(),
            habit_id,
            Schedule::Daily,
            TimeZoneId::parse("UTC").unwrap(),
            Weekday::Monday,
            EffectiveDateRange::new(date(from), to.map(date)).unwrap(),
            instant("2026-01-01T08:00:00Z"),
        )
    };

    let result = EffectiveRevisionHistory::try_new(vec![
        revision(
            "01890f3e-8b9a-7cc2-98c2-1f1f8d662102",
            "2026-01-01",
            Some("2026-03-01"),
        ),
        revision("01890f3e-8b9a-7cc2-98c2-1f1f8d662103", "2026-02-01", None),
    ]);

    assert!(matches!(result, Err(RevisionError::OverlappingRanges)));
}

#[test]
fn measurable_targets_must_match_the_unit_scale() {
    let unit = UnitDefinition {
        id: UnitDefinitionId::parse("01890f3e-8b9a-7cc2-98c2-1f1f8d663101").unwrap(),
        scope: UnitScope::Workspace(workspace_id()),
        name: "kilometres".into(),
        symbol: "km".into(),
        decimal_scale: DecimalScale::new(2).unwrap(),
        dimension: UnitDimension::Distance,
    };
    let mismatched = ScaledValue::parse("5.0", DecimalScale::new(1).unwrap()).unwrap();

    let result = TargetRevision::new(
        TargetRevisionId::parse("01890f3e-8b9a-7cc2-98c2-1f1f8d663102").unwrap(),
        habit_id(0x303),
        TargetDefinition::Measurable {
            target: mismatched,
            unit_id: unit.id,
        },
        Some(&unit),
        EffectiveDateRange::new(date("2026-01-01"), None).unwrap(),
        instant("2026-01-01T08:00:00Z"),
    );

    assert!(matches!(result, Err(RevisionError::ScaleIncompatible(_))));
}

#[test]
fn archive_and_tombstone_are_effective_dated_and_restore_is_validated() {
    let id = habit_id(0x401);
    let mut habit = habit(id, None);
    let graph = ParentGraph::try_new([ParentNode {
        habit_id: id,
        workspace_id: workspace_id(),
        parent_id: None,
    }])
    .unwrap();

    habit
        .archive(date("2026-02-01"), instant("2026-01-20T08:00:00Z"))
        .unwrap();
    assert!(habit.is_obligation_active_on(date("2026-01-31")));
    assert!(!habit.is_obligation_active_on(date("2026-02-01")));

    habit
        .tombstone(
            date("2026-02-10"),
            instant("2026-02-10T08:00:00Z"),
            DestructiveDeleteConfirmation::confirmed(),
        )
        .unwrap();
    assert_eq!(habit.lifecycle(), HabitLifecycle::Tombstoned);
    assert_eq!(
        habit.archive(date("2026-02-11"), instant("2026-02-11T08:00:00Z")),
        Err(HabitError::Tombstoned)
    );

    habit
        .restore(date("2026-03-01"), instant("2026-03-01T08:00:00Z"), &graph)
        .unwrap();
    assert!(habit.is_obligation_active_on(date("2026-03-01")));
    assert_eq!(habit.lifecycle_events().len(), 3);
}

#[test]
fn restoration_rejects_an_unvalidated_parent_relation() {
    let parent = habit_id(0x501);
    let child = habit_id(0x502);
    let mut child_habit = habit(child, Some(parent));
    child_habit
        .archive(date("2026-02-01"), instant("2026-02-01T08:00:00Z"))
        .unwrap();
    let graph_without_child = ParentGraph::try_new([ParentNode {
        habit_id: parent,
        workspace_id: workspace_id(),
        parent_id: None,
    }])
    .unwrap();

    assert!(matches!(
        child_habit.restore(
            date("2026-03-01"),
            instant("2026-03-01T08:00:00Z"),
            &graph_without_child
        ),
        Err(HabitError::Parent(_))
    ));
}

#[test]
fn audit_actor_is_a_pure_domain_value() {
    assert_eq!(actor().kind, ActorKind::User);
}
