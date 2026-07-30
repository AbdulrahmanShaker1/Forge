use forge_domain::{
    audit::{ActorKind, AuditActor, ChangeSource},
    habit::{Habit, HabitKind, NewHabit, TrackingMode},
    identity::{
        ActorId, CategoryId, DeviceId, HabitId, IdentifierError, OccurrenceId, ScheduleRevisionId,
        TargetRevisionId, WorkspaceId,
    },
    measurement::{DecimalScale, ScaledValue},
    occurrence_policy::generate_occurrence_drafts,
    progress::{
        NewOccurrence, Occurrence, ProgressEvent, ProgressEventKind, RequiredAmount,
        ResolutionState,
    },
    resolution_policy::{
        anti_habit_observation, reduce_progress_events, AntiHabitObservation, ProgressReduction,
    },
    revision::{EffectiveRevisionHistory, TargetDefinition, TargetRevision},
    schedule::{Schedule, ScheduleRevision, WeekdaySet, WeeklyQuota},
    statistics::{
        calculate_consistency, calculate_streaks, derive_parent_completion,
        evaluate_perfect_period, occurrence_standing, ChildOutcome, OccurrenceRecord,
        OccurrenceStanding, ParentStatus, PerfectPeriodStatus, Ratio, StreakStatus,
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

fn habit(number: u64, kind: HabitKind, tracking_mode: TrackingMode, start_date: &str) -> Habit {
    Habit::new(NewHabit {
        id: id(number),
        workspace_id: id::<WorkspaceId>(1),
        category_id: id::<CategoryId>(2),
        parent_id: None,
        kind,
        tracking_mode,
        name: "Test habit".into(),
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

#[allow(clippy::too_many_arguments)]
fn occurrence(
    number: u64,
    habit_id: HabitId,
    start: &str,
    end: &str,
    effective_date: &str,
    required_amount: RequiredAmount,
    minimum_distinct_dates: Option<u8>,
    timezone: &str,
) -> Occurrence {
    let effective_local_date = date(effective_date);
    Occurrence::new(NewOccurrence {
        id: id(number),
        habit_id,
        schedule_revision_id: id::<ScheduleRevisionId>(number + 10_000),
        target_revision_id: id::<TargetRevisionId>(number + 20_000),
        window: UtcWindow::new(instant(start), instant(end)).unwrap(),
        effective_local_date,
        local_period_key: LocalPeriodKey::Day(effective_local_date),
        schedule_timezone: TimeZoneId::parse(timezone).unwrap(),
        required_amount,
        minimum_distinct_dates,
        generated_at: instant("2026-01-01T00:00:00Z"),
    })
    .unwrap()
}

fn event(
    number: u64,
    occurrence: &Occurrence,
    kind: ProgressEventKind,
    effective_date: &str,
    recorded_at: &str,
) -> ProgressEvent {
    ProgressEvent {
        id: id(number),
        occurrence_id: occurrence.id,
        habit_id: occurrence.habit_id,
        kind,
        effective_date: date(effective_date),
        recorded_at: instant(recorded_at),
        actor: AuditActor {
            actor_id: id::<ActorId>(3),
            kind: ActorKind::User,
        },
        device_id: id::<DeviceId>(4),
        source: ChangeSource::TodayDashboard,
        note_id: None,
        supersedes_id: None,
        sync_operation_id: None,
    }
}

fn reduction(state: ResolutionState, successful_binary_units: u8) -> ProgressReduction {
    ProgressReduction {
        state,
        resolved_total: Some(ScaledValue::from_scaled_units(
            i64::from(successful_binary_units),
            DecimalScale::ZERO,
        )),
        successful_binary_units,
        distinct_progress_dates: successful_binary_units,
        active_event_count: usize::from(state != ResolutionState::Unknown),
    }
}

fn binary_target(
    number: u64,
    habit_id: HabitId,
    effective_range: EffectiveDateRange,
) -> TargetRevision {
    TargetRevision::new(
        id::<TargetRevisionId>(number),
        habit_id,
        TargetDefinition::Binary,
        None,
        effective_range,
        instant("2026-01-01T00:00:00Z"),
    )
    .unwrap()
}

#[test]
fn scenario_01_anti_habit_silence() {
    let habit_id = id::<HabitId>(101);
    let occurrence = occurrence(
        102,
        habit_id,
        "2026-07-28T00:00:00Z",
        "2026-07-29T00:00:00Z",
        "2026-07-28",
        RequiredAmount::BinaryUnits(1),
        None,
        "UTC",
    );
    let resolved =
        reduce_progress_events(&occurrence, HabitKind::AntiHabit, TrackingMode::Binary, &[])
            .unwrap();

    assert_eq!(resolved.state, ResolutionState::Unknown);
    assert_eq!(anti_habit_observation(&resolved), None);

    let summary = calculate_consistency(
        &[OccurrenceRecord {
            occurrence: &occurrence,
            reduction: &resolved,
            is_derived_parent: false,
        }],
        interval("2026-07-28", "2026-07-29"),
        instant("2026-07-30T00:00:00Z"),
    )
    .unwrap();
    assert_eq!(summary.adherence, Some(Ratio::new(0, 1).unwrap()));
    assert_eq!(summary.logging_coverage, Some(Ratio::new(0, 1).unwrap()));
}

#[test]
fn scenario_02_anti_habit_explicit_occurrence() {
    let habit_id = id::<HabitId>(201);
    let occurrence = occurrence(
        202,
        habit_id,
        "2026-07-28T00:00:00Z",
        "2026-07-29T00:00:00Z",
        "2026-07-28",
        RequiredAmount::BinaryUnits(1),
        None,
        "UTC",
    );
    let events = [event(
        203,
        &occurrence,
        ProgressEventKind::AntiHabitOccurred,
        "2026-07-28",
        "2026-07-28T20:00:00Z",
    )];
    let resolved = reduce_progress_events(
        &occurrence,
        HabitKind::AntiHabit,
        TrackingMode::Binary,
        &events,
    )
    .unwrap();

    assert_eq!(resolved.state, ResolutionState::AntiHabitOccurred);
    assert_eq!(
        anti_habit_observation(&resolved),
        Some(AntiHabitObservation::Occurred)
    );

    let summary = calculate_consistency(
        &[OccurrenceRecord {
            occurrence: &occurrence,
            reduction: &resolved,
            is_derived_parent: false,
        }],
        interval("2026-07-28", "2026-07-29"),
        instant("2026-07-30T00:00:00Z"),
    )
    .unwrap();
    assert_eq!(summary.adherence, Some(Ratio::new(0, 1).unwrap()));
    assert_eq!(summary.logging_coverage, Some(Ratio::new(1, 1).unwrap()));
}

#[test]
fn scenario_03_measurable_target() {
    let habit_id = id::<HabitId>(301);
    let scale = DecimalScale::ZERO;
    let occurrence = occurrence(
        302,
        habit_id,
        "2026-07-28T00:00:00Z",
        "2026-07-29T00:00:00Z",
        "2026-07-28",
        RequiredAmount::Measurable(ScaledValue::from_scaled_units(8, scale)),
        None,
        "UTC",
    );
    let first = event(
        303,
        &occurrence,
        ProgressEventKind::MeasurableAdded(ScaledValue::from_scaled_units(3, scale)),
        "2026-07-28",
        "2026-07-28T08:00:00Z",
    );
    let second = event(
        304,
        &occurrence,
        ProgressEventKind::MeasurableAdded(ScaledValue::from_scaled_units(5, scale)),
        "2026-07-28",
        "2026-07-28T12:00:00Z",
    );
    let third = event(
        305,
        &occurrence,
        ProgressEventKind::MeasurableAdded(ScaledValue::from_scaled_units(2, scale)),
        "2026-07-28",
        "2026-07-28T18:00:00Z",
    );

    let at_target = reduce_progress_events(
        &occurrence,
        HabitKind::Habit,
        TrackingMode::Measurable,
        &[first.clone(), second.clone()],
    )
    .unwrap();
    assert_eq!(at_target.state, ResolutionState::Success);
    assert_eq!(at_target.resolved_total.unwrap().scaled_units(), 8);

    let above_target = reduce_progress_events(
        &occurrence,
        HabitKind::Habit,
        TrackingMode::Measurable,
        &[third, second, first],
    )
    .unwrap();
    assert_eq!(above_target.state, ResolutionState::Success);
    assert_eq!(above_target.resolved_total.unwrap().scaled_units(), 10);

    let summary = calculate_consistency(
        &[OccurrenceRecord {
            occurrence: &occurrence,
            reduction: &above_target,
            is_derived_parent: false,
        }],
        interval("2026-07-28", "2026-07-29"),
        instant("2026-07-30T00:00:00Z"),
    )
    .unwrap();
    assert_eq!(summary.adherence, Some(Ratio::new(1, 1).unwrap()));
}

#[test]
fn scenario_04_x_times_per_week() {
    let habit_id = id::<HabitId>(401);
    let occurrence = occurrence(
        402,
        habit_id,
        "2026-07-20T00:00:00Z",
        "2026-07-27T00:00:00Z",
        "2026-07-26",
        RequiredAmount::BinaryUnits(3),
        Some(3),
        "UTC",
    );
    let monday = event(
        403,
        &occurrence,
        ProgressEventKind::BinaryCompleted,
        "2026-07-20",
        "2026-07-20T18:00:00Z",
    );
    let wednesday = event(
        404,
        &occurrence,
        ProgressEventKind::BinaryCompleted,
        "2026-07-22",
        "2026-07-22T18:00:00Z",
    );
    let friday = event(
        405,
        &occurrence,
        ProgressEventKind::BinaryCompleted,
        "2026-07-24",
        "2026-07-24T18:00:00Z",
    );

    let complete = reduce_progress_events(
        &occurrence,
        HabitKind::Habit,
        TrackingMode::Binary,
        &[friday, wednesday.clone(), monday.clone()],
    )
    .unwrap();
    assert_eq!(complete.state, ResolutionState::Success);
    assert_eq!(complete.successful_binary_units, 3);

    let incomplete = reduce_progress_events(
        &occurrence,
        HabitKind::Habit,
        TrackingMode::Binary,
        &[monday, wednesday],
    )
    .unwrap();
    assert_eq!(incomplete.state, ResolutionState::Partial);
    assert_eq!(
        occurrence_standing(&occurrence, &incomplete, instant("2026-07-28T00:00:00Z")),
        OccurrenceStanding::Broken
    );
}

#[test]
fn scenario_05_open_weekly_window() {
    let habit_id = id::<HabitId>(501);
    let first = occurrence(
        502,
        habit_id,
        "2026-07-06T00:00:00Z",
        "2026-07-13T00:00:00Z",
        "2026-07-12",
        RequiredAmount::BinaryUnits(3),
        Some(3),
        "UTC",
    );
    let second = occurrence(
        503,
        habit_id,
        "2026-07-13T00:00:00Z",
        "2026-07-20T00:00:00Z",
        "2026-07-19",
        RequiredAmount::BinaryUnits(3),
        Some(3),
        "UTC",
    );
    let current = occurrence(
        504,
        habit_id,
        "2026-07-20T00:00:00Z",
        "2026-07-27T00:00:00Z",
        "2026-07-26",
        RequiredAmount::BinaryUnits(3),
        Some(3),
        "UTC",
    );
    let current_events = [
        event(
            505,
            &current,
            ProgressEventKind::BinaryCompleted,
            "2026-07-20",
            "2026-07-20T18:00:00Z",
        ),
        event(
            506,
            &current,
            ProgressEventKind::BinaryCompleted,
            "2026-07-22",
            "2026-07-22T18:00:00Z",
        ),
    ];
    let current_reduction = reduce_progress_events(
        &current,
        HabitKind::Habit,
        TrackingMode::Binary,
        &current_events,
    )
    .unwrap();
    let first_success = reduction(ResolutionState::Success, 3);
    let second_success = reduction(ResolutionState::Success, 3);
    let records = [
        OccurrenceRecord {
            occurrence: &first,
            reduction: &first_success,
            is_derived_parent: false,
        },
        OccurrenceRecord {
            occurrence: &second,
            reduction: &second_success,
            is_derived_parent: false,
        },
        OccurrenceRecord {
            occurrence: &current,
            reduction: &current_reduction,
            is_derived_parent: false,
        },
    ];
    let as_of = instant("2026-07-23T12:00:00Z");

    assert_eq!(
        occurrence_standing(&current, &current_reduction, as_of),
        OccurrenceStanding::OnTrack
    );
    assert_eq!(
        calculate_streaks(&records, &[], as_of),
        forge_domain::statistics::StreakSummary {
            current: 2,
            longest: 2,
            status: StreakStatus::OnTrack,
        }
    );
}

#[test]
fn scenario_06_schedule_edit() {
    let habit = habit(601, HabitKind::Habit, TrackingMode::Binary, "2026-07-01");
    let habit_id = habit.id();
    let old_schedule = ScheduleRevision::new(
        id(602),
        habit_id,
        Schedule::Daily,
        TimeZoneId::parse("UTC").unwrap(),
        Weekday::Monday,
        EffectiveDateRange::new(date("2026-07-01"), Some(date("2026-08-03"))).unwrap(),
        instant("2026-07-01T00:00:00Z"),
    );
    let weekdays = WeekdaySet::new([
        Weekday::Monday,
        Weekday::Tuesday,
        Weekday::Wednesday,
        Weekday::Thursday,
        Weekday::Friday,
    ])
    .unwrap();
    let new_schedule = ScheduleRevision::new(
        id(603),
        habit_id,
        Schedule::SelectedWeekdays { weekdays },
        TimeZoneId::parse("UTC").unwrap(),
        Weekday::Monday,
        EffectiveDateRange::new(date("2026-08-03"), None).unwrap(),
        instant("2026-07-30T00:00:00Z"),
    );
    let schedules = EffectiveRevisionHistory::try_new(vec![new_schedule, old_schedule]).unwrap();
    let targets = EffectiveRevisionHistory::try_new(vec![binary_target(
        604,
        habit_id,
        EffectiveDateRange::new(date("2026-07-01"), None).unwrap(),
    )])
    .unwrap();

    let drafts = generate_occurrence_drafts(
        &habit,
        &schedules,
        &targets,
        interval("2026-07-31", "2026-08-10"),
    )
    .unwrap();
    let due_dates: Vec<_> = drafts
        .iter()
        .map(|draft| draft.effective_local_date.to_string())
        .collect();

    assert!(due_dates.contains(&"2026-08-01".to_owned()));
    assert!(due_dates.contains(&"2026-08-02".to_owned()));
    assert!(due_dates.contains(&"2026-08-03".to_owned()));
    assert!(!due_dates.contains(&"2026-08-08".to_owned()));
    assert!(!due_dates.contains(&"2026-08-09".to_owned()));
}

#[test]
fn scenario_07_parent_completion() {
    let incomplete = derive_parent_completion(&[
        ChildOutcome::Resolved(ResolutionState::Success),
        ChildOutcome::Resolved(ResolutionState::Success),
        ChildOutcome::Resolved(ResolutionState::Unknown),
    ]);
    assert_eq!(incomplete.status, ParentStatus::Incomplete);

    let complete = derive_parent_completion(&[
        ChildOutcome::Resolved(ResolutionState::Success),
        ChildOutcome::Resolved(ResolutionState::Success),
        ChildOutcome::Resolved(ResolutionState::Success),
    ]);
    assert_eq!(complete.status, ParentStatus::Success);
    assert_eq!(complete.global_completion_credit(), 0);
}

#[test]
fn scenario_08_excusal() {
    let habit_id = id::<HabitId>(801);
    let first = occurrence(
        802,
        habit_id,
        "2026-07-20T00:00:00Z",
        "2026-07-21T00:00:00Z",
        "2026-07-20",
        RequiredAmount::BinaryUnits(1),
        None,
        "UTC",
    );
    let travel_day = occurrence(
        803,
        habit_id,
        "2026-07-21T00:00:00Z",
        "2026-07-22T00:00:00Z",
        "2026-07-21",
        RequiredAmount::BinaryUnits(1),
        None,
        "UTC",
    );
    let third = occurrence(
        804,
        habit_id,
        "2026-07-22T00:00:00Z",
        "2026-07-23T00:00:00Z",
        "2026-07-22",
        RequiredAmount::BinaryUnits(1),
        None,
        "UTC",
    );
    let success_one = reduction(ResolutionState::Success, 1);
    let success_two = reduction(ResolutionState::Success, 1);
    let excusal_event = [event(
        805,
        &travel_day,
        ProgressEventKind::Excused,
        "2026-07-21",
        "2026-07-21T12:00:00Z",
    )];
    let excused = reduce_progress_events(
        &travel_day,
        HabitKind::Habit,
        TrackingMode::Binary,
        &excusal_event,
    )
    .unwrap();
    let records = [
        OccurrenceRecord {
            occurrence: &first,
            reduction: &success_one,
            is_derived_parent: false,
        },
        OccurrenceRecord {
            occurrence: &travel_day,
            reduction: &excused,
            is_derived_parent: false,
        },
        OccurrenceRecord {
            occurrence: &third,
            reduction: &success_two,
            is_derived_parent: false,
        },
    ];
    let as_of = instant("2026-07-24T00:00:00Z");

    let consistency =
        calculate_consistency(&records, interval("2026-07-20", "2026-07-23"), as_of).unwrap();
    assert_eq!(consistency.eligible_occurrences, 2);
    assert_eq!(consistency.adherence, Some(Ratio::new(1, 1).unwrap()));

    let streak = calculate_streaks(&records, &[], as_of);
    assert_eq!(streak.current, 2);
    assert_eq!(streak.longest, 2);
}

#[test]
fn scenario_16_perfect_empty_day() {
    assert_eq!(
        evaluate_perfect_period(
            &[],
            interval("2026-07-28", "2026-07-29"),
            instant("2026-07-30T00:00:00Z"),
        ),
        PerfectPeriodStatus::NoObligations
    );
}

#[test]
fn scenario_17_timezone_travel() {
    let habit = habit(1_701, HabitKind::Habit, TrackingMode::Binary, "2026-07-30");
    let habit_id = habit.id();
    let schedule = ScheduleRevision::new(
        id(1_702),
        habit_id,
        Schedule::Daily,
        TimeZoneId::parse("Africa/Cairo").unwrap(),
        Weekday::Saturday,
        EffectiveDateRange::new(date("2026-07-30"), None).unwrap(),
        instant("2026-07-29T00:00:00Z"),
    );
    let schedules = EffectiveRevisionHistory::try_new(vec![schedule]).unwrap();
    let targets = EffectiveRevisionHistory::try_new(vec![binary_target(
        1_703,
        habit_id,
        EffectiveDateRange::new(date("2026-07-30"), None).unwrap(),
    )])
    .unwrap();
    let draft = generate_occurrence_drafts(
        &habit,
        &schedules,
        &targets,
        interval("2026-07-30", "2026-07-31"),
    )
    .unwrap()
    .remove(0);
    let occurrence = draft
        .materialize(id::<OccurrenceId>(1_704), instant("2026-07-30T08:00:00Z"))
        .unwrap();

    let _new_profile_timezone = TimeZoneId::parse("America/New_York").unwrap();

    assert_eq!(occurrence.effective_local_date, date("2026-07-30"));
    assert_eq!(occurrence.schedule_timezone.as_str(), "Africa/Cairo");
    assert_eq!(
        occurrence.window.starts_at(),
        instant("2026-07-29T21:00:00Z")
    );
}

#[test]
fn x_per_week_quota_value_remains_capped_at_seven_dates() {
    assert!(WeeklyQuota::new(7).is_ok());
    assert!(WeeklyQuota::new(8).is_err());
}
