use forge_domain::{
    audit::{ActorKind, AuditActor, ChangeSource},
    habit::{
        Habit, HabitKind, NewHabit, ParentGraph, ParentNode, ParentValidationError, TrackingMode,
    },
    identity::{
        ActorId, CategoryId, DeviceId, HabitId, IdentifierError, TargetRevisionId, WorkspaceId,
    },
    measurement::{DecimalScale, MeasurementError, ScaledValue},
    occurrence_policy::generate_occurrence_drafts,
    progress::{
        NewOccurrence, Occurrence, ProgressEvent, ProgressEventKind, RequiredAmount,
        ResolutionState,
    },
    resolution_policy::{
        anti_habit_observation, reduce_progress_events, AntiHabitObservation, ResolutionError,
    },
    revision::{EffectiveRevisionHistory, RevisionError, TargetDefinition, TargetRevision},
    schedule::{MonthDay, Schedule, ScheduleRevision, WeeklyQuota},
    statistics::{
        calculate_consistency, derive_parent_completion, ChildOutcome, OccurrenceRecord,
        ParentStatus, Ratio,
    },
    temporal::{
        DateInterval, EffectiveDate, EffectiveDateRange, LocalPeriodKey, TimeZoneId, UtcInstant,
        UtcWindow, Weekday,
    },
};
use std::{fmt::Debug, str::FromStr};

fn id<T>(number: u64) -> T
where
    T: FromStr<Err = IdentifierError>,
    T::Err: Debug,
{
    format!("01890f3e-8b9a-7cc2-98c2-{number:012x}")
        .parse()
        .unwrap()
}

fn date(value: &str) -> EffectiveDate {
    value.parse().unwrap()
}

fn instant(value: &str) -> UtcInstant {
    value.parse().unwrap()
}

fn interval(start: &str, end: &str) -> DateInterval {
    DateInterval::new(date(start), date(end)).unwrap()
}

fn habit(number: u64, tracking_mode: TrackingMode, start_date: &str) -> Habit {
    Habit::new(NewHabit {
        id: id(number),
        workspace_id: id::<WorkspaceId>(1),
        category_id: id::<CategoryId>(2),
        parent_id: None,
        kind: HabitKind::Habit,
        tracking_mode,
        name: "Test".into(),
        description: "".into(),
        private_notes: "".into(),
        icon: "check".into(),
        color: "accent".into(),
        start_date: date(start_date),
        end_date: None,
        display_order: 0,
        created_at: instant("2026-01-01T00:00:00Z"),
    })
    .unwrap()
}

fn occurrence(target: ScaledValue) -> Occurrence {
    let effective_date = date("2026-07-28");
    Occurrence::new(NewOccurrence {
        id: id(101),
        habit_id: id(102),
        schedule_revision_id: id(103),
        target_revision_id: id(104),
        window: UtcWindow::new(
            instant("2026-07-28T00:00:00Z"),
            instant("2026-07-29T00:00:00Z"),
        )
        .unwrap(),
        effective_local_date: effective_date,
        local_period_key: LocalPeriodKey::Day(effective_date),
        schedule_timezone: TimeZoneId::parse("UTC").unwrap(),
        required_amount: RequiredAmount::Measurable(target),
        minimum_distinct_dates: None,
        generated_at: instant("2026-07-28T00:00:00Z"),
    })
    .unwrap()
}

fn event(
    number: u64,
    occurrence: &Occurrence,
    kind: ProgressEventKind,
    recorded_at: &str,
) -> ProgressEvent {
    ProgressEvent {
        id: id(number),
        occurrence_id: occurrence.id,
        habit_id: occurrence.habit_id,
        kind,
        effective_date: occurrence.effective_local_date,
        recorded_at: instant(recorded_at),
        actor: AuditActor {
            actor_id: id::<ActorId>(3),
            kind: ActorKind::User,
        },
        device_id: id::<DeviceId>(4),
        source: ChangeSource::HistoryEditor,
        note_id: None,
        supersedes_id: None,
        sync_operation_id: None,
    }
}

fn binary_target(habit_id: HabitId, start: &str) -> TargetRevision {
    TargetRevision::new(
        id::<TargetRevisionId>(9_001),
        habit_id,
        TargetDefinition::Binary,
        None,
        EffectiveDateRange::new(date(start), None).unwrap(),
        instant("2026-01-01T00:00:00Z"),
    )
    .unwrap()
}

#[test]
fn direct_total_correction_resets_prior_additions_and_later_additions_accumulate() {
    let scale = DecimalScale::ZERO;
    let occurrence = occurrence(ScaledValue::from_scaled_units(8, scale));
    let add_three = event(
        201,
        &occurrence,
        ProgressEventKind::MeasurableAdded(ScaledValue::from_scaled_units(3, scale)),
        "2026-07-28T08:00:00Z",
    );
    let add_five = event(
        202,
        &occurrence,
        ProgressEventKind::MeasurableAdded(ScaledValue::from_scaled_units(5, scale)),
        "2026-07-28T09:00:00Z",
    );
    let correction = event(
        203,
        &occurrence,
        ProgressEventKind::MeasurableTotalCorrected(ScaledValue::from_scaled_units(4, scale)),
        "2026-07-28T10:00:00Z",
    );
    let add_two = event(
        204,
        &occurrence,
        ProgressEventKind::MeasurableAdded(ScaledValue::from_scaled_units(2, scale)),
        "2026-07-28T11:00:00Z",
    );

    let resolved = reduce_progress_events(
        &occurrence,
        HabitKind::Habit,
        TrackingMode::Measurable,
        &[add_two, correction, add_five, add_three],
    )
    .unwrap();

    assert_eq!(resolved.resolved_total.unwrap().scaled_units(), 6);
    assert_eq!(resolved.state, ResolutionState::Partial);
}

#[test]
fn anti_habit_success_is_explicit_and_active_excusal_has_precedence() {
    let target = ScaledValue::from_scaled_units(1, DecimalScale::ZERO);
    let occurrence = occurrence(target);
    let success = event(
        251,
        &occurrence,
        ProgressEventKind::AntiHabitSuccess,
        "2026-07-28T08:00:00Z",
    );
    let excusal = event(
        252,
        &occurrence,
        ProgressEventKind::Excused,
        "2026-07-28T09:00:00Z",
    );
    let revoked = event(
        253,
        &occurrence,
        ProgressEventKind::ExcusalRevoked,
        "2026-07-28T10:00:00Z",
    );

    let excused = reduce_progress_events(
        &occurrence,
        HabitKind::AntiHabit,
        TrackingMode::Measurable,
        &[success.clone(), excusal.clone()],
    )
    .unwrap();
    assert_eq!(excused.state, ResolutionState::Excused);
    assert_eq!(anti_habit_observation(&excused), None);

    let explicitly_successful = reduce_progress_events(
        &occurrence,
        HabitKind::AntiHabit,
        TrackingMode::Measurable,
        &[success, excusal, revoked],
    )
    .unwrap();
    assert_eq!(explicitly_successful.state, ResolutionState::Success);
    assert_eq!(
        anti_habit_observation(&explicitly_successful),
        Some(AntiHabitObservation::DidNotOccur)
    );
    let consistency = calculate_consistency(
        &[OccurrenceRecord {
            occurrence: &occurrence,
            reduction: &explicitly_successful,
            is_derived_parent: false,
        }],
        interval("2026-07-28", "2026-07-29"),
        instant("2026-07-30T00:00:00Z"),
    )
    .unwrap();
    assert_eq!(consistency.adherence, Some(Ratio::new(1, 1).unwrap()));
}

#[test]
fn retraction_and_causal_order_control_active_events() {
    let scale = DecimalScale::ZERO;
    let occurrence = occurrence(ScaledValue::from_scaled_units(8, scale));
    let add = event(
        301,
        &occurrence,
        ProgressEventKind::MeasurableAdded(ScaledValue::from_scaled_units(5, scale)),
        "2026-07-28T08:00:00Z",
    );
    let mut retraction = event(
        302,
        &occurrence,
        ProgressEventKind::Retracted,
        "2026-07-28T09:00:00Z",
    );
    retraction.supersedes_id = Some(add.id);

    let resolved = reduce_progress_events(
        &occurrence,
        HabitKind::Habit,
        TrackingMode::Measurable,
        &[retraction, add],
    )
    .unwrap();
    assert_eq!(resolved.state, ResolutionState::Unknown);
    assert_eq!(resolved.resolved_total.unwrap().scaled_units(), 0);
}

#[test]
fn additive_path_reports_scale_mismatch_and_overflow() {
    let target_scale = DecimalScale::new(1).unwrap();
    let occurrence = occurrence(ScaledValue::from_scaled_units(i64::MAX, target_scale));
    let wrong_scale = event(
        401,
        &occurrence,
        ProgressEventKind::MeasurableAdded(ScaledValue::from_scaled_units(
            1,
            DecimalScale::new(2).unwrap(),
        )),
        "2026-07-28T08:00:00Z",
    );
    assert!(matches!(
        reduce_progress_events(
            &occurrence,
            HabitKind::Habit,
            TrackingMode::Measurable,
            &[wrong_scale]
        ),
        Err(ResolutionError::Measurement(
            MeasurementError::ScaleMismatch { .. }
        ))
    ));

    let max = event(
        402,
        &occurrence,
        ProgressEventKind::MeasurableAdded(ScaledValue::from_scaled_units(i64::MAX, target_scale)),
        "2026-07-28T08:00:00Z",
    );
    let one = event(
        403,
        &occurrence,
        ProgressEventKind::MeasurableAdded(ScaledValue::from_scaled_units(1, target_scale)),
        "2026-07-28T09:00:00Z",
    );
    assert!(matches!(
        reduce_progress_events(
            &occurrence,
            HabitKind::Habit,
            TrackingMode::Measurable,
            &[max, one]
        ),
        Err(ResolutionError::Measurement(
            MeasurementError::ArithmeticOverflow
        ))
    ));
}

#[test]
fn revision_overlap_is_rejected_before_generation() {
    let habit = habit(501, TrackingMode::Binary, "2026-01-01");
    let first = ScheduleRevision::new(
        id(502),
        habit.id(),
        Schedule::Daily,
        TimeZoneId::parse("UTC").unwrap(),
        Weekday::Monday,
        EffectiveDateRange::new(date("2026-01-01"), Some(date("2026-03-01"))).unwrap(),
        instant("2026-01-01T00:00:00Z"),
    );
    let overlapping = ScheduleRevision::new(
        id(503),
        habit.id(),
        Schedule::Weekly,
        TimeZoneId::parse("UTC").unwrap(),
        Weekday::Monday,
        EffectiveDateRange::new(date("2026-02-01"), None).unwrap(),
        instant("2026-02-01T00:00:00Z"),
    );

    assert!(matches!(
        EffectiveRevisionHistory::try_new(vec![first, overlapping]),
        Err(RevisionError::OverlappingRanges)
    ));
}

#[test]
fn archive_boundary_stops_new_daily_occurrences_without_removing_prior_ones() {
    let mut habit = habit(601, TrackingMode::Binary, "2026-07-01");
    habit
        .archive(date("2026-07-03"), instant("2026-07-02T12:00:00Z"))
        .unwrap();
    let schedule = ScheduleRevision::new(
        id(602),
        habit.id(),
        Schedule::Daily,
        TimeZoneId::parse("UTC").unwrap(),
        Weekday::Monday,
        EffectiveDateRange::new(date("2026-07-01"), None).unwrap(),
        instant("2026-07-01T00:00:00Z"),
    );
    let schedules = EffectiveRevisionHistory::try_new(vec![schedule]).unwrap();
    let targets =
        EffectiveRevisionHistory::try_new(vec![binary_target(habit.id(), "2026-07-01")]).unwrap();

    let drafts = generate_occurrence_drafts(
        &habit,
        &schedules,
        &targets,
        interval("2026-07-01", "2026-07-06"),
    )
    .unwrap();
    let dates: Vec<_> = drafts
        .iter()
        .map(|draft| draft.effective_local_date.to_string())
        .collect();
    assert_eq!(dates, ["2026-07-01", "2026-07-02"]);
}

#[test]
fn archive_preserves_a_weekly_obligation_that_already_started() {
    let mut habit = habit(651, TrackingMode::Binary, "2026-07-06");
    habit
        .archive(date("2026-07-09"), instant("2026-07-09T12:00:00Z"))
        .unwrap();
    let schedule = ScheduleRevision::new(
        id(652),
        habit.id(),
        Schedule::Weekly,
        TimeZoneId::parse("UTC").unwrap(),
        Weekday::Monday,
        EffectiveDateRange::new(date("2026-07-06"), None).unwrap(),
        instant("2026-07-06T00:00:00Z"),
    );
    let schedules = EffectiveRevisionHistory::try_new(vec![schedule]).unwrap();
    let targets =
        EffectiveRevisionHistory::try_new(vec![binary_target(habit.id(), "2026-07-06")]).unwrap();

    let drafts = generate_occurrence_drafts(
        &habit,
        &schedules,
        &targets,
        interval("2026-07-10", "2026-07-11"),
    )
    .unwrap();

    assert_eq!(drafts.len(), 1);
    assert_eq!(
        drafts[0].window.starts_at(),
        instant("2026-07-06T00:00:00Z")
    );
    assert_eq!(drafts[0].window.ends_at(), instant("2026-07-13T00:00:00Z"));
}

#[test]
fn local_day_windows_follow_dst_instead_of_assuming_twenty_four_hours() {
    let habit = habit(701, TrackingMode::Binary, "2026-03-08");
    let schedule = ScheduleRevision::new(
        id(702),
        habit.id(),
        Schedule::Daily,
        TimeZoneId::parse("America/New_York").unwrap(),
        Weekday::Sunday,
        EffectiveDateRange::new(date("2026-03-08"), None).unwrap(),
        instant("2026-01-01T00:00:00Z"),
    );
    let schedules = EffectiveRevisionHistory::try_new(vec![schedule]).unwrap();
    let targets =
        EffectiveRevisionHistory::try_new(vec![binary_target(habit.id(), "2026-03-08")]).unwrap();

    let spring = generate_occurrence_drafts(
        &habit,
        &schedules,
        &targets,
        interval("2026-03-08", "2026-03-09"),
    )
    .unwrap()
    .remove(0);
    assert_eq!(
        spring
            .window
            .ends_at()
            .as_datetime()
            .signed_duration_since(spring.window.starts_at().as_datetime())
            .num_hours(),
        23
    );

    let autumn = generate_occurrence_drafts(
        &habit,
        &schedules,
        &targets,
        interval("2026-11-01", "2026-11-02"),
    )
    .unwrap()
    .remove(0);
    assert_eq!(
        autumn
            .window
            .ends_at()
            .as_datetime()
            .signed_duration_since(autumn.window.starts_at().as_datetime())
            .num_hours(),
        25
    );
}

#[test]
fn monthly_generation_uses_the_clamped_local_due_boundary() {
    let habit = habit(725, TrackingMode::Binary, "2026-04-01");
    let schedule = ScheduleRevision::new(
        id(726),
        habit.id(),
        Schedule::Monthly {
            target_day: MonthDay::new(31).unwrap(),
        },
        TimeZoneId::parse("UTC").unwrap(),
        Weekday::Monday,
        EffectiveDateRange::new(date("2026-04-01"), None).unwrap(),
        instant("2026-04-01T00:00:00Z"),
    );
    let schedules = EffectiveRevisionHistory::try_new(vec![schedule]).unwrap();
    let targets =
        EffectiveRevisionHistory::try_new(vec![binary_target(habit.id(), "2026-04-01")]).unwrap();

    let draft = generate_occurrence_drafts(
        &habit,
        &schedules,
        &targets,
        interval("2026-04-15", "2026-04-16"),
    )
    .unwrap()
    .remove(0);

    assert_eq!(draft.effective_local_date, date("2026-04-30"));
    assert_eq!(draft.window.starts_at(), instant("2026-04-01T00:00:00Z"));
    assert_eq!(draft.window.ends_at(), instant("2026-05-01T00:00:00Z"));
}

#[test]
fn habit_created_midweek_gets_the_open_window_without_backdating_it() {
    let habit = habit(751, TrackingMode::Binary, "2026-07-09");
    let schedule = ScheduleRevision::new(
        id(752),
        habit.id(),
        Schedule::Weekly,
        TimeZoneId::parse("UTC").unwrap(),
        Weekday::Monday,
        EffectiveDateRange::new(date("2026-07-09"), None).unwrap(),
        instant("2026-07-09T08:00:00Z"),
    );
    let schedules = EffectiveRevisionHistory::try_new(vec![schedule]).unwrap();
    let targets =
        EffectiveRevisionHistory::try_new(vec![binary_target(habit.id(), "2026-07-09")]).unwrap();

    let draft = generate_occurrence_drafts(
        &habit,
        &schedules,
        &targets,
        interval("2026-07-09", "2026-07-10"),
    )
    .unwrap()
    .remove(0);

    assert_eq!(draft.window.starts_at(), instant("2026-07-09T00:00:00Z"));
    assert_eq!(draft.window.ends_at(), instant("2026-07-13T00:00:00Z"));
    assert_eq!(draft.effective_local_date, date("2026-07-12"));
}

#[test]
fn x_per_week_generation_creates_one_weekly_quota_occurrence() {
    let habit = habit(775, TrackingMode::Binary, "2026-07-06");
    let schedule = ScheduleRevision::new(
        id(776),
        habit.id(),
        Schedule::TimesPerWeek {
            quota: WeeklyQuota::new(3).unwrap(),
        },
        TimeZoneId::parse("UTC").unwrap(),
        Weekday::Monday,
        EffectiveDateRange::new(date("2026-07-06"), None).unwrap(),
        instant("2026-07-06T00:00:00Z"),
    );
    let schedules = EffectiveRevisionHistory::try_new(vec![schedule]).unwrap();
    let targets =
        EffectiveRevisionHistory::try_new(vec![binary_target(habit.id(), "2026-07-06")]).unwrap();

    let drafts = generate_occurrence_drafts(
        &habit,
        &schedules,
        &targets,
        interval("2026-07-06", "2026-07-13"),
    )
    .unwrap();

    assert_eq!(drafts.len(), 1);
    assert_eq!(drafts[0].required_amount, RequiredAmount::BinaryUnits(3));
    assert_eq!(drafts[0].minimum_distinct_dates, Some(3));
    assert!(matches!(
        drafts[0].local_period_key,
        LocalPeriodKey::Week { .. }
    ));
}

#[test]
fn x_per_week_counts_only_one_binary_unit_per_local_date() {
    let target = ScaledValue::from_scaled_units(1, DecimalScale::ZERO);
    let mut occurrence = occurrence(target);
    occurrence.required_amount = RequiredAmount::BinaryUnits(3);
    occurrence.minimum_distinct_dates = Some(3);
    let monday_one = event(
        801,
        &occurrence,
        ProgressEventKind::BinaryCompleted,
        "2026-07-20T08:00:00Z",
    );
    let monday_two = event(
        802,
        &occurrence,
        ProgressEventKind::BinaryCompleted,
        "2026-07-20T09:00:00Z",
    );
    let wednesday = ProgressEvent {
        effective_date: date("2026-07-22"),
        ..event(
            803,
            &occurrence,
            ProgressEventKind::BinaryCompleted,
            "2026-07-22T08:00:00Z",
        )
    };

    let resolved = reduce_progress_events(
        &occurrence,
        HabitKind::Habit,
        TrackingMode::Binary,
        &[monday_one, monday_two, wednesday],
    )
    .unwrap();
    assert_eq!(resolved.successful_binary_units, 2);
    assert_eq!(resolved.state, ResolutionState::Partial);
}

#[test]
fn parent_policy_preserves_hierarchy_validation_and_all_excused_is_not_eligible() {
    let workspace_id = id::<WorkspaceId>(901);
    let root = id::<HabitId>(902);
    let child = id::<HabitId>(903);
    let grandchild = id::<HabitId>(904);
    let graph = ParentGraph::try_new([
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
    .unwrap();
    assert!(matches!(
        graph.with_assignment(root, Some(grandchild)),
        Err(ParentValidationError::CycleDetected(_))
    ));

    let derived = derive_parent_completion(&[
        ChildOutcome::NotScheduled,
        ChildOutcome::Resolved(ResolutionState::Excused),
    ]);
    assert_eq!(derived.status, ParentStatus::NotEligible);
    assert_eq!(derived.global_completion_credit(), 0);
}
