#![forbid(unsafe_code)]

use forge_application::{DatabaseStatusPort, DatabaseStatusService};
use serde::Serialize;
use ts_rs::TS;

mod tauri_commands;

pub const LAYER_NAME: &str = "interface";
pub const APPLICATION_LAYER_NAME: &str = forge_application::LAYER_NAME;
pub type DesktopAppHandle = tauri::AppHandle;

#[derive(Clone)]
pub struct SystemStatusState {
    service: DatabaseStatusService,
}

impl SystemStatusState {
    pub fn new(port: impl DatabaseStatusPort + 'static) -> Self {
        Self {
            service: DatabaseStatusService::new(port),
        }
    }
}

pub fn register_commands<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder.invoke_handler(tauri::generate_handler![tauri_commands::get_system_status])
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, TS)]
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
