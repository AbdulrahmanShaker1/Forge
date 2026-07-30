use crate::{SystemStatusState, SystemStatusViewModel};
use tauri::State;

#[tauri::command]
pub async fn get_system_status(
    state: State<'_, SystemStatusState>,
) -> Result<SystemStatusViewModel, String> {
    state.view_model().await
}
