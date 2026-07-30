use forge_interface::SystemStatusViewModel;
use std::{env, fs, path::PathBuf};
use ts_rs::TS;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output_directory = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .ok_or("expected generated-binding output directory")?;

    fs::create_dir_all(&output_directory)?;
    SystemStatusViewModel::export_all_to(output_directory)?;

    Ok(())
}
