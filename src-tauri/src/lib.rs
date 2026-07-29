#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let _architecture_layers = (
        forge_infrastructure::LAYER_NAME,
        forge_interface::LAYER_NAME,
    );

    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
