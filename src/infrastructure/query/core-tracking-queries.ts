import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import {
  addMeasurableProgress,
  correctMeasurableTotal,
  createHabit,
  excuseOccurrence,
  listCurrentDueOpenOccurrences,
  recordAntiHabitOccurrence,
  recordAntiHabitSuccess,
  recordBinaryResolution,
} from "@/infrastructure/tauri/core-tracking-client";
import type { BinaryProgressRequestViewModel } from "@/types/generated/binary-progress-request-view-model";
import type { CreateHabitRequestViewModel } from "@/types/generated/create-habit-request-view-model";
import type { ListOccurrencesRequestViewModel } from "@/types/generated/list-occurrences-request-view-model";
import type { MeasurableProgressRequestViewModel } from "@/types/generated/measurable-progress-request-view-model";
import type { ProgressRequestViewModel } from "@/types/generated/progress-request-view-model";

const currentOccurrencesKey = ["current-occurrences"] as const;

export function useCurrentOccurrencesQuery(
  request: ListOccurrencesRequestViewModel,
) {
  return useQuery({
    queryKey: [...currentOccurrencesKey, request],
    queryFn: () => listCurrentDueOpenOccurrences(request),
  });
}

function useInvalidateCurrentOccurrences() {
  const queryClient = useQueryClient();

  return () =>
    queryClient.invalidateQueries({ queryKey: currentOccurrencesKey });
}

export function useCreateHabitMutation() {
  const invalidate = useInvalidateCurrentOccurrences();

  return useMutation({
    mutationFn: (request: CreateHabitRequestViewModel) => createHabit(request),
    onSuccess: invalidate,
  });
}

export function useRecordBinaryResolutionMutation() {
  const invalidate = useInvalidateCurrentOccurrences();

  return useMutation({
    mutationFn: (request: BinaryProgressRequestViewModel) =>
      recordBinaryResolution(request),
    onSuccess: invalidate,
  });
}

export function useRecordAntiHabitSuccessMutation() {
  const invalidate = useInvalidateCurrentOccurrences();

  return useMutation({
    mutationFn: (request: ProgressRequestViewModel) =>
      recordAntiHabitSuccess(request),
    onSuccess: invalidate,
  });
}

export function useRecordAntiHabitOccurrenceMutation() {
  const invalidate = useInvalidateCurrentOccurrences();

  return useMutation({
    mutationFn: (request: ProgressRequestViewModel) =>
      recordAntiHabitOccurrence(request),
    onSuccess: invalidate,
  });
}

export function useAddMeasurableProgressMutation() {
  const invalidate = useInvalidateCurrentOccurrences();

  return useMutation({
    mutationFn: (request: MeasurableProgressRequestViewModel) =>
      addMeasurableProgress(request),
    onSuccess: invalidate,
  });
}

export function useCorrectMeasurableTotalMutation() {
  const invalidate = useInvalidateCurrentOccurrences();

  return useMutation({
    mutationFn: (request: MeasurableProgressRequestViewModel) =>
      correctMeasurableTotal(request),
    onSuccess: invalidate,
  });
}

export function useExcuseOccurrenceMutation() {
  const invalidate = useInvalidateCurrentOccurrences();

  return useMutation({
    mutationFn: (request: ProgressRequestViewModel) =>
      excuseOccurrence(request),
    onSuccess: invalidate,
  });
}
