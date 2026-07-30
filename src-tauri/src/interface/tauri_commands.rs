use crate::{
    BinaryProgressRequestViewModel, CoreTrackingState, CreateHabitRequestViewModel,
    CreateHabitResultViewModel, ListOccurrencesRequestViewModel,
    MeasurableProgressRequestViewModel, OccurrenceViewModel, ProgressCommitViewModel,
    ProgressRequestViewModel, SystemStatusState, SystemStatusViewModel,
};
use tauri::State;

#[tauri::command]
pub async fn get_system_status(
    state: State<'_, SystemStatusState>,
) -> Result<SystemStatusViewModel, String> {
    state.view_model().await
}

#[tauri::command]
pub async fn create_habit(
    state: State<'_, CoreTrackingState>,
    request: CreateHabitRequestViewModel,
) -> Result<CreateHabitResultViewModel, String> {
    state.create_habit(request).await
}

#[tauri::command]
pub async fn list_current_due_open_occurrences(
    state: State<'_, CoreTrackingState>,
    request: ListOccurrencesRequestViewModel,
) -> Result<Vec<OccurrenceViewModel>, String> {
    state.list_occurrences(request).await
}

#[tauri::command]
pub async fn record_binary_resolution(
    state: State<'_, CoreTrackingState>,
    request: BinaryProgressRequestViewModel,
) -> Result<ProgressCommitViewModel, String> {
    state.record_binary(request).await
}

#[tauri::command]
pub async fn record_anti_habit_success(
    state: State<'_, CoreTrackingState>,
    request: ProgressRequestViewModel,
) -> Result<ProgressCommitViewModel, String> {
    state.record_anti_success(request).await
}

#[tauri::command]
pub async fn record_anti_habit_occurrence(
    state: State<'_, CoreTrackingState>,
    request: ProgressRequestViewModel,
) -> Result<ProgressCommitViewModel, String> {
    state.record_anti_occurrence(request).await
}

#[tauri::command]
pub async fn add_measurable_progress(
    state: State<'_, CoreTrackingState>,
    request: MeasurableProgressRequestViewModel,
) -> Result<ProgressCommitViewModel, String> {
    state.add_measurement(request).await
}

#[tauri::command]
pub async fn correct_measurable_total(
    state: State<'_, CoreTrackingState>,
    request: MeasurableProgressRequestViewModel,
) -> Result<ProgressCommitViewModel, String> {
    state.correct_measurement(request).await
}

#[tauri::command]
pub async fn excuse_occurrence(
    state: State<'_, CoreTrackingState>,
    request: ProgressRequestViewModel,
) -> Result<ProgressCommitViewModel, String> {
    state.excuse(request).await
}
