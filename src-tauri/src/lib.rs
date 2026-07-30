use forge_infrastructure::{SqliteDatabase, SystemCoreRuntime};
use forge_interface::{CoreTrackingState, SystemStatusState};
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

fn database_directory(app: &AppHandle) -> Result<PathBuf, tauri::Error> {
    #[cfg(debug_assertions)]
    if let Some(e2e_directory) = std::env::var_os("FORGE_E2E_APP_DATA_DIR") {
        return Ok(PathBuf::from(e2e_directory));
    }

    app.path().app_data_dir()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default();

    #[cfg(debug_assertions)]
    {
        builder = builder.plugin(tauri_plugin_wdio_webdriver::init());
    }

    builder = forge_interface::register_commands(builder);

    builder
        .setup(|app| {
            let app_data_directory = database_directory(app.handle())?;
            std::fs::create_dir_all(&app_data_directory)?;
            let database_path = app_data_directory.join("forge.sqlite3");

            let database = tauri::async_runtime::block_on(SqliteDatabase::open(&database_path))?;
            app.manage(SystemStatusState::new(database.status_repository()));
            app.manage(CoreTrackingState::new(
                database.core_tracking_repository(),
                SystemCoreRuntime,
            ));

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
