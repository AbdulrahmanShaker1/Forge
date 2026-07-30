use forge_interface::{
    BinaryProgressRequestViewModel, CreateHabitRequestViewModel, CreateHabitResultViewModel,
    ListOccurrencesRequestViewModel, MeasurableProgressRequestViewModel, OccurrenceViewModel,
    ProgressCommitViewModel, ProgressRequestViewModel, ScheduleInputViewModel,
    SystemStatusViewModel, TargetInputViewModel,
};
use std::{env, fs, path::PathBuf};
use ts_rs::TS;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output_directory = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .ok_or("expected generated-binding output directory")?;

    fs::create_dir_all(&output_directory)?;
    SystemStatusViewModel::export_all_to(&output_directory)?;
    CreateHabitRequestViewModel::export_all_to(&output_directory)?;
    ScheduleInputViewModel::export_all_to(&output_directory)?;
    TargetInputViewModel::export_all_to(&output_directory)?;
    CreateHabitResultViewModel::export_all_to(&output_directory)?;
    ListOccurrencesRequestViewModel::export_all_to(&output_directory)?;
    ProgressRequestViewModel::export_all_to(&output_directory)?;
    BinaryProgressRequestViewModel::export_all_to(&output_directory)?;
    MeasurableProgressRequestViewModel::export_all_to(&output_directory)?;
    ProgressCommitViewModel::export_all_to(&output_directory)?;
    OccurrenceViewModel::export_all_to(&output_directory)?;

    Ok(())
}
