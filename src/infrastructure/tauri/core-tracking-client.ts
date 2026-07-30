import { invoke } from "@tauri-apps/api/core";

import type { BinaryProgressRequestViewModel } from "@/types/generated/binary-progress-request-view-model";
import type { CreateHabitRequestViewModel } from "@/types/generated/create-habit-request-view-model";
import type { CreateHabitResultViewModel } from "@/types/generated/create-habit-result-view-model";
import type { ListOccurrencesRequestViewModel } from "@/types/generated/list-occurrences-request-view-model";
import type { MeasurableProgressRequestViewModel } from "@/types/generated/measurable-progress-request-view-model";
import type { OccurrenceViewModel } from "@/types/generated/occurrence-view-model";
import type { ProgressCommitViewModel } from "@/types/generated/progress-commit-view-model";
import type { ProgressRequestViewModel } from "@/types/generated/progress-request-view-model";

export function createHabit(
  request: CreateHabitRequestViewModel,
): Promise<CreateHabitResultViewModel> {
  return invoke<CreateHabitResultViewModel>("create_habit", { request });
}

export function listCurrentDueOpenOccurrences(
  request: ListOccurrencesRequestViewModel,
): Promise<Array<OccurrenceViewModel>> {
  return invoke<Array<OccurrenceViewModel>>(
    "list_current_due_open_occurrences",
    { request },
  );
}

export function recordBinaryResolution(
  request: BinaryProgressRequestViewModel,
): Promise<ProgressCommitViewModel> {
  return invoke<ProgressCommitViewModel>("record_binary_resolution", {
    request,
  });
}

export function recordAntiHabitSuccess(
  request: ProgressRequestViewModel,
): Promise<ProgressCommitViewModel> {
  return invoke<ProgressCommitViewModel>("record_anti_habit_success", {
    request,
  });
}

export function recordAntiHabitOccurrence(
  request: ProgressRequestViewModel,
): Promise<ProgressCommitViewModel> {
  return invoke<ProgressCommitViewModel>("record_anti_habit_occurrence", {
    request,
  });
}

export function addMeasurableProgress(
  request: MeasurableProgressRequestViewModel,
): Promise<ProgressCommitViewModel> {
  return invoke<ProgressCommitViewModel>("add_measurable_progress", {
    request,
  });
}

export function correctMeasurableTotal(
  request: MeasurableProgressRequestViewModel,
): Promise<ProgressCommitViewModel> {
  return invoke<ProgressCommitViewModel>("correct_measurable_total", {
    request,
  });
}

export function excuseOccurrence(
  request: ProgressRequestViewModel,
): Promise<ProgressCommitViewModel> {
  return invoke<ProgressCommitViewModel>("excuse_occurrence", { request });
}
