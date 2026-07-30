#![forbid(unsafe_code)]

use forge_application::{
    CoreRuntimePort, CoreTrackingPort, CoreTrackingService, CreateHabitIntent, CreateTarget,
    DatabaseStatusPort, DatabaseStatusService, DecimalScale, EffectiveDate, EventCommit, HabitId,
    HabitKind, MeasurableProgressIntent, MonthDay, OccurrenceId, OccurrenceStanding,
    OccurrenceSummary, ProgressIntent, ScaledValue, Schedule, SyncOperationId, TimeZoneId,
    TrackingMode, UnitDimension, Weekday, WeekdaySet, WeeklyQuota,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

mod tauri_commands;

pub const LAYER_NAME: &str = "interface";
pub const APPLICATION_LAYER_NAME: &str = forge_application::LAYER_NAME;
pub type DesktopAppHandle = tauri::AppHandle;

#[derive(Clone)]
pub struct SystemStatusState {
    service: DatabaseStatusService,
}

#[derive(Clone)]
pub struct CoreTrackingState {
    service: CoreTrackingService,
}

impl CoreTrackingState {
    pub fn new(
        repository: impl CoreTrackingPort + 'static,
        runtime: impl CoreRuntimePort + 'static,
    ) -> Self {
        Self {
            service: CoreTrackingService::new(repository, runtime),
        }
    }
}

impl CreateHabitRequestViewModel {
    fn try_into_intent(self) -> Result<CreateHabitIntent, String> {
        let tracking_mode = parse_tracking_mode(&self.tracking_mode)?;
        let target = parse_target(self.target)?;
        Ok(CreateHabitIntent {
            kind: parse_habit_kind(&self.kind)?,
            tracking_mode,
            name: require_nonempty("habit name", self.name)?.into_boxed_str(),
            description: self.description.into_boxed_str(),
            private_notes: self.private_notes.into_boxed_str(),
            icon: self.icon.into_boxed_str(),
            color: self.color.into_boxed_str(),
            parent_id: self
                .parent_habit_id
                .as_deref()
                .map(parse_id::<HabitId>)
                .transpose()?,
            schedule: parse_schedule(self.schedule)?,
            timezone: parse_timezone(&self.timezone)?,
            week_start: parse_weekday(&self.week_start)?,
            target,
            start_date: parse_effective_date(&self.start_local_date)?,
            end_date: self
                .end_local_date
                .as_deref()
                .map(parse_effective_date)
                .transpose()?,
        })
    }
}

impl From<EventCommit> for ProgressCommitViewModel {
    fn from(value: EventCommit) -> Self {
        Self {
            duplicate: value.duplicate,
        }
    }
}

impl From<OccurrenceSummary> for OccurrenceViewModel {
    fn from(value: OccurrenceSummary) -> Self {
        Self {
            occurrence_id: value.occurrence_id.to_string(),
            habit_id: value.habit_id.to_string(),
            habit_name: value.habit_name.into(),
            habit_kind: habit_kind_name(value.habit_kind).to_owned(),
            tracking_mode: tracking_mode_name(value.tracking_mode).to_owned(),
            effective_local_date: value.effective_local_date.to_string(),
            window_starts_at: value.window_starts_at.to_string(),
            window_ends_at: value.window_ends_at.to_string(),
            state: resolution_state_name(value.state).to_owned(),
            standing: occurrence_standing_name(value.standing).to_owned(),
            resolved_total: value.resolved_total.map(|total| total.to_string()),
            required_total: value.required_total.map(|total| total.to_string()),
            successful_binary_units: value.successful_binary_units,
            required_binary_units: value.required_binary_units,
            unit_symbol: value.unit_symbol.map(Into::into),
        }
    }
}

fn parse_progress_intent(
    occurrence_id: &str,
    operation_id: &str,
) -> Result<ProgressIntent, String> {
    Ok(ProgressIntent {
        occurrence_id: parse_id::<OccurrenceId>(occurrence_id)?,
        operation_id: parse_id::<SyncOperationId>(operation_id)?,
    })
}

fn parse_measurable_intent(
    request: MeasurableProgressRequestViewModel,
) -> Result<MeasurableProgressIntent, String> {
    let scale = DecimalScale::new(request.scale).map_err(|error| error.to_string())?;
    Ok(MeasurableProgressIntent {
        occurrence_id: parse_id(&request.occurrence_id)?,
        operation_id: parse_id(&request.operation_id)?,
        amount: ScaledValue::parse(&request.value, scale).map_err(|error| error.to_string())?,
    })
}

fn parse_target(input: TargetInputViewModel) -> Result<CreateTarget, String> {
    match input {
        TargetInputViewModel::Binary => Ok(CreateTarget::Binary),
        TargetInputViewModel::Measurable {
            value,
            scale,
            unit_name,
            unit_symbol,
            unit_dimension,
        } => {
            let scale = DecimalScale::new(scale).map_err(|error| error.to_string())?;
            Ok(CreateTarget::Measurable {
                target: ScaledValue::parse(&value, scale).map_err(|error| error.to_string())?,
                unit_name: require_nonempty("unit name", unit_name)?.into_boxed_str(),
                unit_symbol: require_nonempty("unit symbol", unit_symbol)?.into_boxed_str(),
                unit_dimension: parse_unit_dimension(&unit_dimension),
            })
        }
    }
}

fn parse_schedule(input: ScheduleInputViewModel) -> Result<Schedule, String> {
    match input {
        ScheduleInputViewModel::Daily => Ok(Schedule::Daily),
        ScheduleInputViewModel::Weekly => Ok(Schedule::Weekly),
        ScheduleInputViewModel::Monthly { day } => MonthDay::new(day)
            .map(|target_day| Schedule::Monthly { target_day })
            .map_err(|error| error.to_string()),
        ScheduleInputViewModel::TimesPerWeek { quota } => WeeklyQuota::new(quota)
            .map(|quota| Schedule::TimesPerWeek { quota })
            .map_err(|error| error.to_string()),
        ScheduleInputViewModel::SelectedWeekdays { weekdays } => {
            let weekdays = weekdays
                .iter()
                .map(|weekday| parse_weekday(weekday))
                .collect::<Result<Vec<_>, _>>()?;
            WeekdaySet::new(weekdays)
                .map(|weekdays| Schedule::SelectedWeekdays { weekdays })
                .map_err(|error| error.to_string())
        }
    }
}

fn parse_habit_kind(value: &str) -> Result<HabitKind, String> {
    match value {
        "habit" => Ok(HabitKind::Habit),
        "anti_habit" => Ok(HabitKind::AntiHabit),
        _ => Err("habit kind must be \"habit\" or \"anti_habit\"".to_owned()),
    }
}

fn parse_tracking_mode(value: &str) -> Result<TrackingMode, String> {
    match value {
        "binary" => Ok(TrackingMode::Binary),
        "measurable" => Ok(TrackingMode::Measurable),
        _ => Err("tracking mode must be \"binary\" or \"measurable\"".to_owned()),
    }
}

fn parse_weekday(value: &str) -> Result<Weekday, String> {
    match value.to_ascii_lowercase().as_str() {
        "monday" => Ok(Weekday::Monday),
        "tuesday" => Ok(Weekday::Tuesday),
        "wednesday" => Ok(Weekday::Wednesday),
        "thursday" => Ok(Weekday::Thursday),
        "friday" => Ok(Weekday::Friday),
        "saturday" => Ok(Weekday::Saturday),
        "sunday" => Ok(Weekday::Sunday),
        _ => Err(format!("\"{value}\" is not a weekday")),
    }
}

fn parse_timezone(value: &str) -> Result<TimeZoneId, String> {
    TimeZoneId::parse(value).map_err(|error| error.to_string())
}

fn parse_effective_date(value: &str) -> Result<EffectiveDate, String> {
    EffectiveDate::parse_iso(value).map_err(|error| error.to_string())
}

fn parse_id<T>(value: &str) -> Result<T, String>
where
    T: std::str::FromStr,
    T::Err: std::fmt::Display,
{
    value.parse().map_err(|error: T::Err| error.to_string())
}

fn parse_unit_dimension(value: &str) -> UnitDimension {
    match value {
        "count" => UnitDimension::Count,
        "distance" => UnitDimension::Distance,
        "duration" => UnitDimension::Duration,
        "volume" => UnitDimension::Volume,
        custom => UnitDimension::Custom(custom.to_owned().into_boxed_str()),
    }
}

fn require_nonempty(field: &str, value: String) -> Result<String, String> {
    if value.trim().is_empty() {
        Err(format!("{field} cannot be empty"))
    } else {
        Ok(value)
    }
}

fn habit_kind_name(kind: HabitKind) -> &'static str {
    match kind {
        HabitKind::Habit => "habit",
        HabitKind::AntiHabit => "anti_habit",
    }
}

fn tracking_mode_name(mode: TrackingMode) -> &'static str {
    match mode {
        TrackingMode::Binary => "binary",
        TrackingMode::Measurable => "measurable",
    }
}

fn resolution_state_name(state: forge_application::ResolutionState) -> &'static str {
    match state {
        forge_application::ResolutionState::Unknown => "unknown",
        forge_application::ResolutionState::Success => "success",
        forge_application::ResolutionState::ExplicitFailure => "explicit_failure",
        forge_application::ResolutionState::AntiHabitOccurred => "anti_habit_occurred",
        forge_application::ResolutionState::Partial => "partial",
        forge_application::ResolutionState::Excused => "excused",
    }
}

fn occurrence_standing_name(standing: OccurrenceStanding) -> &'static str {
    match standing {
        OccurrenceStanding::Future => "future",
        OccurrenceStanding::Success => "success",
        OccurrenceStanding::Excused => "excused",
        OccurrenceStanding::OnTrack => "on_track",
        OccurrenceStanding::Broken => "broken",
    }
}

impl SystemStatusState {
    pub fn new(port: impl DatabaseStatusPort + 'static) -> Self {
        Self {
            service: DatabaseStatusService::new(port),
        }
    }
}

pub fn register_commands<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder.invoke_handler(tauri::generate_handler![
        tauri_commands::get_system_status,
        tauri_commands::create_habit,
        tauri_commands::list_current_due_open_occurrences,
        tauri_commands::record_binary_resolution,
        tauri_commands::record_anti_habit_success,
        tauri_commands::record_anti_habit_occurrence,
        tauri_commands::add_measurable_progress,
        tauri_commands::correct_measurable_total,
        tauri_commands::excuse_occurrence,
    ])
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase", export_to = "system-status-view-model.ts")]
pub struct SystemStatusViewModel {
    pub database_status: String,
    #[ts(type = "number")]
    pub schema_version: i64,
}

impl SystemStatusState {
    async fn view_model(&self) -> Result<SystemStatusViewModel, String> {
        let status = self
            .service
            .get_status()
            .await
            .map_err(|error| error.to_string())?;

        Ok(SystemStatusViewModel {
            database_status: "ready".to_owned(),
            schema_version: status.schema_version,
        })
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(
    rename_all = "camelCase",
    export_to = "create-habit-request-view-model.ts"
)]
pub struct CreateHabitRequestViewModel {
    pub kind: String,
    pub tracking_mode: String,
    pub name: String,
    pub description: String,
    pub private_notes: String,
    pub icon: String,
    pub color: String,
    pub parent_habit_id: Option<String>,
    pub schedule: ScheduleInputViewModel,
    pub timezone: String,
    pub week_start: String,
    pub target: TargetInputViewModel,
    pub start_local_date: String,
    pub end_local_date: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
#[ts(export_to = "schedule-input-view-model.ts")]
pub enum ScheduleInputViewModel {
    Daily,
    Weekly,
    Monthly { day: u8 },
    TimesPerWeek { quota: u8 },
    SelectedWeekdays { weekdays: Vec<String> },
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
#[ts(export_to = "target-input-view-model.ts")]
pub enum TargetInputViewModel {
    Binary,
    Measurable {
        value: String,
        scale: u8,
        unit_name: String,
        unit_symbol: String,
        unit_dimension: String,
    },
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(
    rename_all = "camelCase",
    export_to = "create-habit-result-view-model.ts"
)]
pub struct CreateHabitResultViewModel {
    pub habit_id: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(
    rename_all = "camelCase",
    export_to = "list-occurrences-request-view-model.ts"
)]
pub struct ListOccurrencesRequestViewModel {
    pub profile_timezone: String,
    pub week_start: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase", export_to = "progress-request-view-model.ts")]
pub struct ProgressRequestViewModel {
    pub occurrence_id: String,
    pub operation_id: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(
    rename_all = "camelCase",
    export_to = "binary-progress-request-view-model.ts"
)]
pub struct BinaryProgressRequestViewModel {
    pub occurrence_id: String,
    pub operation_id: String,
    pub completed: bool,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(
    rename_all = "camelCase",
    export_to = "measurable-progress-request-view-model.ts"
)]
pub struct MeasurableProgressRequestViewModel {
    pub occurrence_id: String,
    pub operation_id: String,
    pub value: String,
    pub scale: u8,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase", export_to = "progress-commit-view-model.ts")]
pub struct ProgressCommitViewModel {
    pub duplicate: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase", export_to = "occurrence-view-model.ts")]
pub struct OccurrenceViewModel {
    pub occurrence_id: String,
    pub habit_id: String,
    pub habit_name: String,
    pub habit_kind: String,
    pub tracking_mode: String,
    pub effective_local_date: String,
    pub window_starts_at: String,
    pub window_ends_at: String,
    pub state: String,
    pub standing: String,
    pub resolved_total: Option<String>,
    pub required_total: Option<String>,
    pub successful_binary_units: u8,
    pub required_binary_units: Option<u8>,
    pub unit_symbol: Option<String>,
}

impl CoreTrackingState {
    async fn create_habit(
        &self,
        request: CreateHabitRequestViewModel,
    ) -> Result<CreateHabitResultViewModel, String> {
        let intent = request.try_into_intent()?;
        self.service
            .create_habit(intent)
            .await
            .map(|habit_id| CreateHabitResultViewModel {
                habit_id: habit_id.to_string(),
            })
            .map_err(|error| error.to_string())
    }

    async fn list_occurrences(
        &self,
        request: ListOccurrencesRequestViewModel,
    ) -> Result<Vec<OccurrenceViewModel>, String> {
        let timezone = parse_timezone(&request.profile_timezone)?;
        let week_start = parse_weekday(&request.week_start)?;
        self.service
            .list_current_due_open_occurrences(&timezone, week_start)
            .await
            .map(|occurrences| {
                occurrences
                    .into_iter()
                    .map(OccurrenceViewModel::from)
                    .collect()
            })
            .map_err(|error| error.to_string())
    }

    async fn record_binary(
        &self,
        request: BinaryProgressRequestViewModel,
    ) -> Result<ProgressCommitViewModel, String> {
        let intent = parse_progress_intent(&request.occurrence_id, &request.operation_id)?;
        self.service
            .record_binary_resolution(intent, request.completed)
            .await
            .map(Into::into)
            .map_err(|error| error.to_string())
    }

    async fn record_anti_success(
        &self,
        request: ProgressRequestViewModel,
    ) -> Result<ProgressCommitViewModel, String> {
        self.service
            .record_anti_habit_success(parse_progress_intent(
                &request.occurrence_id,
                &request.operation_id,
            )?)
            .await
            .map(Into::into)
            .map_err(|error| error.to_string())
    }

    async fn record_anti_occurrence(
        &self,
        request: ProgressRequestViewModel,
    ) -> Result<ProgressCommitViewModel, String> {
        self.service
            .record_anti_habit_occurrence(parse_progress_intent(
                &request.occurrence_id,
                &request.operation_id,
            )?)
            .await
            .map(Into::into)
            .map_err(|error| error.to_string())
    }

    async fn add_measurement(
        &self,
        request: MeasurableProgressRequestViewModel,
    ) -> Result<ProgressCommitViewModel, String> {
        self.service
            .add_measurable_progress(parse_measurable_intent(request)?)
            .await
            .map(Into::into)
            .map_err(|error| error.to_string())
    }

    async fn correct_measurement(
        &self,
        request: MeasurableProgressRequestViewModel,
    ) -> Result<ProgressCommitViewModel, String> {
        self.service
            .correct_measurable_total(parse_measurable_intent(request)?)
            .await
            .map(Into::into)
            .map_err(|error| error.to_string())
    }

    async fn excuse(
        &self,
        request: ProgressRequestViewModel,
    ) -> Result<ProgressCommitViewModel, String> {
        self.service
            .excuse_occurrence(parse_progress_intent(
                &request.occurrence_id,
                &request.operation_id,
            )?)
            .await
            .map(Into::into)
            .map_err(|error| error.to_string())
    }
}
