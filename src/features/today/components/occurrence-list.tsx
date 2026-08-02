import { useState } from "react";

import {
  Button,
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
  Input,
  Label,
} from "@/components/ui";
import { createOperationId } from "@/features/today/operation-id";
import {
  useAddMeasurableProgressMutation,
  useCorrectMeasurableTotalMutation,
  useExcuseOccurrenceMutation,
  useRecordAntiHabitOccurrenceMutation,
  useRecordAntiHabitSuccessMutation,
  useRecordBinaryResolutionMutation,
} from "@/infrastructure/query/core-tracking-queries";
import type { OccurrenceViewModel } from "@/types/generated/occurrence-view-model";

type OccurrenceListProps = {
  occurrences: Array<OccurrenceViewModel>;
};

export function OccurrenceList({ occurrences }: OccurrenceListProps) {
  if (occurrences.length === 0) {
    return (
      <p className="text-muted-foreground" data-testid="empty-occurrences">
        No habits are due or open right now. Create one to begin.
      </p>
    );
  }

  return (
    <div className="space-y-4" aria-label="Due and open occurrences">
      {occurrences.map((occurrence) => (
        <OccurrenceCard key={occurrence.occurrenceId} occurrence={occurrence} />
      ))}
    </div>
  );
}

function OccurrenceCard({ occurrence }: { occurrence: OccurrenceViewModel }) {
  const binary = useRecordBinaryResolutionMutation();
  const antiSuccess = useRecordAntiHabitSuccessMutation();
  const antiOccurred = useRecordAntiHabitOccurrenceMutation();
  const addProgress = useAddMeasurableProgressMutation();
  const correctTotal = useCorrectMeasurableTotalMutation();
  const excuse = useExcuseOccurrenceMutation();
  const [addValue, setAddValue] = useState("");
  const [correctedValue, setCorrectedValue] = useState("");
  const [localError, setLocalError] = useState("");
  const isPending =
    binary.isPending ||
    antiSuccess.isPending ||
    antiOccurred.isPending ||
    addProgress.isPending ||
    correctTotal.isPending ||
    excuse.isPending;
  const mutationError =
    binary.error ??
    antiSuccess.error ??
    antiOccurred.error ??
    addProgress.error ??
    correctTotal.error ??
    excuse.error;

  async function addMeasurement() {
    const scale = occurrenceScale(occurrence);
    if (!isCanonicalNonNegative(addValue, scale) || Number(addValue) <= 0) {
      setLocalError(
        `Enter a positive value with exactly ${scale} decimal places.`,
      );
      return;
    }
    setLocalError("");
    try {
      await addProgress.mutateAsync({
        occurrenceId: occurrence.occurrenceId,
        operationId: createOperationId(),
        value: addValue,
        scale,
      });
      setAddValue("");
    } catch {
      // The mutation error is rendered below with aria-live.
    }
  }

  async function correctMeasurement() {
    const scale = occurrenceScale(occurrence);
    if (!isCanonicalNonNegative(correctedValue, scale)) {
      setLocalError(
        `Enter a non-negative total with exactly ${scale} decimal places.`,
      );
      return;
    }
    setLocalError("");
    try {
      await correctTotal.mutateAsync({
        occurrenceId: occurrence.occurrenceId,
        operationId: createOperationId(),
        value: correctedValue,
        scale,
      });
      setCorrectedValue("");
    } catch {
      // The mutation error is rendered below with aria-live.
    }
  }

  const unit = occurrence.unitSymbol ? ` ${occurrence.unitSymbol}` : "";
  const stateLabel = labelForState(occurrence.state);
  const standingLabel = labelForStanding(occurrence.standing);

  return (
    <Card data-testid={`occurrence-${occurrence.occurrenceId}`}>
      <CardHeader>
        <CardTitle>{occurrence.habitName}</CardTitle>
        <CardDescription>
          {labelForKind(occurrence.habitKind)} ·{" "}
          {labelForTracking(occurrence.trackingMode)} · effective{" "}
          {occurrence.effectiveLocalDate}
        </CardDescription>
      </CardHeader>
      <CardContent className="space-y-4">
        <dl className="grid gap-2 text-sm sm:grid-cols-2">
          <div>
            <dt className="text-muted-foreground">Completion state</dt>
            <dd className="font-medium" data-testid="occurrence-state">
              {stateLabel}
            </dd>
          </div>
          <div>
            <dt className="text-muted-foreground">Window standing</dt>
            <dd className="font-medium">{standingLabel}</dd>
          </div>
          {occurrence.trackingMode === "measurable" ? (
            <div>
              <dt className="text-muted-foreground">Measured progress</dt>
              <dd className="font-medium" data-testid="measured-progress">
                {occurrence.resolvedTotal ??
                  zeroAtScale(occurrenceScale(occurrence))}
                {unit} / {occurrence.requiredTotal}
                {unit}
              </dd>
            </div>
          ) : (
            <div>
              <dt className="text-muted-foreground">Completed units</dt>
              <dd className="font-medium">
                {occurrence.successfulBinaryUnits} /{" "}
                {occurrence.requiredBinaryUnits}
              </dd>
            </div>
          )}
        </dl>

        <div
          className="flex flex-wrap gap-2"
          aria-label={`${occurrence.habitName} actions`}
        >
          {occurrence.habitKind === "habit" &&
          occurrence.trackingMode === "binary" ? (
            <Button
              type="button"
              disabled={isPending}
              onClick={() =>
                binary.mutate({
                  occurrenceId: occurrence.occurrenceId,
                  operationId: createOperationId(),
                  completed: true,
                })
              }
            >
              Complete
            </Button>
          ) : null}

          {occurrence.habitKind === "anti_habit" ? (
            <>
              <Button
                type="button"
                disabled={isPending}
                onClick={() =>
                  antiSuccess.mutate({
                    occurrenceId: occurrence.occurrenceId,
                    operationId: createOperationId(),
                  })
                }
              >
                Success
              </Button>
              <Button
                type="button"
                variant="secondary"
                disabled={isPending}
                onClick={() =>
                  antiOccurred.mutate({
                    occurrenceId: occurrence.occurrenceId,
                    operationId: createOperationId(),
                  })
                }
              >
                Occurred
              </Button>
            </>
          ) : null}

          <Button
            type="button"
            variant="secondary"
            disabled={isPending}
            onClick={() =>
              excuse.mutate({
                occurrenceId: occurrence.occurrenceId,
                operationId: createOperationId(),
              })
            }
          >
            Excuse
          </Button>
        </div>

        {occurrence.trackingMode === "measurable" ? (
          <div className="grid gap-4 lg:grid-cols-2">
            <form
              className="space-y-2"
              onSubmit={(event) => {
                event.preventDefault();
                void addMeasurement();
              }}
            >
              <Label htmlFor={`add-${occurrence.occurrenceId}`}>
                Add progress{unit}
              </Label>
              <div className="flex gap-2">
                <Input
                  id={`add-${occurrence.occurrenceId}`}
                  inputMode="decimal"
                  value={addValue}
                  onChange={(event) => setAddValue(event.target.value)}
                />
                <Button type="submit" disabled={isPending}>
                  Add
                </Button>
              </div>
            </form>

            <form
              className="space-y-2"
              onSubmit={(event) => {
                event.preventDefault();
                void correctMeasurement();
              }}
            >
              <Label htmlFor={`correct-${occurrence.occurrenceId}`}>
                Correct total{unit}
              </Label>
              <div className="flex gap-2">
                <Input
                  id={`correct-${occurrence.occurrenceId}`}
                  inputMode="decimal"
                  value={correctedValue}
                  onChange={(event) => setCorrectedValue(event.target.value)}
                />
                <Button type="submit" variant="secondary" disabled={isPending}>
                  Correct
                </Button>
              </div>
            </form>
          </div>
        ) : null}

        <p aria-live="polite" className="text-destructive min-h-5 text-sm">
          {localError ||
            (mutationError instanceof Error ? mutationError.message : "")}
        </p>
      </CardContent>
    </Card>
  );
}

function occurrenceScale(occurrence: OccurrenceViewModel): number {
  const canonical = occurrence.requiredTotal ?? occurrence.resolvedTotal ?? "0";
  return canonical.split(".")[1]?.length ?? 0;
}

function isCanonicalNonNegative(value: string, scale: number): boolean {
  const expression =
    scale === 0
      ? /^(?:0|[1-9]\d*)$/
      : new RegExp(`^(?:0|[1-9]\\d*)\\.\\d{${scale}}$`);
  return expression.test(value);
}

function zeroAtScale(scale: number): string {
  return scale === 0 ? "0" : `0.${"0".repeat(scale)}`;
}

function labelForState(state: string): string {
  const labels: Record<string, string> = {
    unknown: "Unknown — no result logged",
    partial: "Partial",
    success: "Success",
    explicit_failure: "Explicit failure",
    anti_habit_occurred: "Occurred",
    excused: "Excused",
  };
  return labels[state] ?? state;
}

function labelForStanding(standing: string): string {
  const labels: Record<string, string> = {
    future: "Future",
    success: "Success",
    excused: "Excused",
    on_track: "On track",
    broken: "Broken",
  };
  return labels[standing] ?? standing;
}

function labelForKind(kind: string): string {
  return kind === "anti_habit" ? "Anti-habit" : "Habit";
}

function labelForTracking(tracking: string): string {
  return tracking === "measurable" ? "Measurable" : "Binary";
}
