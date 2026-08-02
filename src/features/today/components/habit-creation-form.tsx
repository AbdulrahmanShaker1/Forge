import { zodResolver } from "@hookform/resolvers/zod";
import { useState } from "react";
import { useForm, useWatch } from "react-hook-form";
import { z } from "zod";

import { Button, Input, Label } from "@/components/ui";
import {
  getCurrentLocalDate,
  getTodayRequest,
} from "@/features/today/today-context";
import type { CreateHabitRequestViewModel } from "@/types/generated/create-habit-request-view-model";
import type { ScheduleInputViewModel } from "@/types/generated/schedule-input-view-model";
import type { TargetInputViewModel } from "@/types/generated/target-input-view-model";

const weekdayOptions = [
  ["monday", "Monday"],
  ["tuesday", "Tuesday"],
  ["wednesday", "Wednesday"],
  ["thursday", "Thursday"],
  ["friday", "Friday"],
  ["saturday", "Saturday"],
  ["sunday", "Sunday"],
] as const;

const canonicalPositiveDecimal = /^(?:0|[1-9]\d*)(?:\.\d{1,18})?$/;
const integerFromOneToThirtyOne = /^(?:[1-9]|[12]\d|3[01])$/;
const integerFromOneToSeven = /^[1-7]$/;

const habitCreationSchema = z
  .object({
    name: z.string().trim().min(1, "Enter a habit name.").max(80),
    kind: z.enum(["habit", "anti_habit"]),
    trackingMode: z.enum(["binary", "measurable"]),
    scheduleKind: z.enum([
      "daily",
      "weekly",
      "monthly",
      "times_per_week",
      "selected_weekdays",
    ]),
    monthlyDay: z.string(),
    weeklyQuota: z.string(),
    selectedWeekdays: z.array(z.string()),
    targetValue: z.string(),
    unitName: z.string(),
    unitSymbol: z.string(),
    unitDimension: z.enum(["count", "distance", "duration", "volume"]),
    parentHabitId: z.string(),
  })
  .superRefine((values, context) => {
    if (
      values.scheduleKind === "monthly" &&
      !integerFromOneToThirtyOne.test(values.monthlyDay)
    ) {
      context.addIssue({
        code: "custom",
        path: ["monthlyDay"],
        message: "Enter a day from 1 to 31.",
      });
    }
    if (
      values.scheduleKind === "times_per_week" &&
      !integerFromOneToSeven.test(values.weeklyQuota)
    ) {
      context.addIssue({
        code: "custom",
        path: ["weeklyQuota"],
        message: "Enter a quota from 1 to 7.",
      });
    }
    if (
      values.scheduleKind === "selected_weekdays" &&
      values.selectedWeekdays.length === 0
    ) {
      context.addIssue({
        code: "custom",
        path: ["selectedWeekdays"],
        message: "Choose at least one weekday.",
      });
    }
    if (values.trackingMode === "measurable") {
      if (
        !canonicalPositiveDecimal.test(values.targetValue) ||
        Number(values.targetValue) <= 0
      ) {
        context.addIssue({
          code: "custom",
          path: ["targetValue"],
          message: "Enter a positive target with up to 18 decimal places.",
        });
      }
      if (values.unitName.trim().length === 0) {
        context.addIssue({
          code: "custom",
          path: ["unitName"],
          message: "Enter a unit name.",
        });
      }
      if (values.unitSymbol.trim().length === 0) {
        context.addIssue({
          code: "custom",
          path: ["unitSymbol"],
          message: "Enter a unit symbol.",
        });
      }
    }
  });

type HabitCreationValues = z.infer<typeof habitCreationSchema>;

export type ParentOption = {
  id: string;
  name: string;
};

type HabitCreationFormProps = {
  parents: Array<ParentOption>;
  onCreate: (request: CreateHabitRequestViewModel) => Promise<void>;
};

const selectClassName =
  "border-input bg-surface-inset text-foreground focus-visible:ring-ring h-10 w-full rounded-md border px-3 text-sm outline-none focus-visible:ring-2 disabled:opacity-50";

const defaultValues: HabitCreationValues = {
  name: "",
  kind: "habit",
  trackingMode: "binary",
  scheduleKind: "daily",
  monthlyDay: "1",
  weeklyQuota: "3",
  selectedWeekdays: [],
  targetValue: "1",
  unitName: "times",
  unitSymbol: "x",
  unitDimension: "count",
  parentHabitId: "",
};

export function HabitCreationForm({
  parents,
  onCreate,
}: HabitCreationFormProps) {
  const [resultMessage, setResultMessage] = useState("");
  const form = useForm<HabitCreationValues>({
    resolver: zodResolver(habitCreationSchema),
    defaultValues,
  });
  const scheduleKind = useWatch({
    control: form.control,
    name: "scheduleKind",
  });
  const trackingMode = useWatch({
    control: form.control,
    name: "trackingMode",
  });

  async function handleSubmit(values: HabitCreationValues) {
    setResultMessage("");
    try {
      await onCreate(toCreateHabitRequest(values));
      setResultMessage(`Created “${values.name.trim()}”.`);
      form.reset(defaultValues);
    } catch (error) {
      setResultMessage(
        error instanceof Error ? error.message : "Habit creation failed.",
      );
    }
  }

  return (
    <form
      aria-label="Create a habit"
      className="space-y-5"
      onSubmit={(event) => void form.handleSubmit(handleSubmit)(event)}
    >
      <div className="space-y-2">
        <Label htmlFor="habit-name">Habit name</Label>
        <Input
          id="habit-name"
          autoComplete="off"
          placeholder="Read a book"
          {...form.register("name")}
        />
        <FieldError message={form.formState.errors.name?.message} />
      </div>

      <div className="grid gap-4 md:grid-cols-2">
        <div className="space-y-2">
          <Label htmlFor="habit-kind">Type</Label>
          <select
            id="habit-kind"
            className={selectClassName}
            {...form.register("kind")}
          >
            <option value="habit">Habit</option>
            <option value="anti_habit">Anti-habit</option>
          </select>
        </div>

        <div className="space-y-2">
          <Label htmlFor="tracking-mode">Tracking mode</Label>
          <select
            id="tracking-mode"
            className={selectClassName}
            {...form.register("trackingMode")}
          >
            <option value="binary">Binary</option>
            <option value="measurable">Measurable</option>
          </select>
        </div>
      </div>

      <div className="space-y-2">
        <Label htmlFor="schedule-kind">Schedule</Label>
        <select
          id="schedule-kind"
          className={selectClassName}
          {...form.register("scheduleKind")}
        >
          <option value="daily">Daily</option>
          <option value="weekly">Weekly</option>
          <option value="monthly">Monthly</option>
          <option value="times_per_week">X times per week</option>
          <option value="selected_weekdays">Selected weekdays</option>
        </select>
      </div>

      {scheduleKind === "monthly" ? (
        <div className="space-y-2">
          <Label htmlFor="monthly-day">Day of month</Label>
          <Input
            id="monthly-day"
            inputMode="numeric"
            {...form.register("monthlyDay")}
          />
          <FieldError message={form.formState.errors.monthlyDay?.message} />
        </div>
      ) : null}

      {scheduleKind === "times_per_week" ? (
        <div className="space-y-2">
          <Label htmlFor="weekly-quota">Times per week</Label>
          <Input
            id="weekly-quota"
            inputMode="numeric"
            {...form.register("weeklyQuota")}
          />
          <FieldError message={form.formState.errors.weeklyQuota?.message} />
        </div>
      ) : null}

      {scheduleKind === "selected_weekdays" ? (
        <fieldset className="space-y-2">
          <legend className="text-sm font-medium">Weekdays</legend>
          <div className="grid gap-2 sm:grid-cols-2">
            {weekdayOptions.map(([value, label]) => (
              <label key={value} className="flex items-center gap-2 text-sm">
                <input
                  type="checkbox"
                  value={value}
                  {...form.register("selectedWeekdays")}
                />
                {label}
              </label>
            ))}
          </div>
          <FieldError
            message={form.formState.errors.selectedWeekdays?.message}
          />
        </fieldset>
      ) : null}

      {trackingMode === "measurable" ? (
        <fieldset className="grid gap-4 md:grid-cols-2">
          <legend className="text-sm font-medium md:col-span-2">
            Measurement target and unit
          </legend>
          <div className="space-y-2">
            <Label htmlFor="target-value">Target</Label>
            <Input
              id="target-value"
              inputMode="decimal"
              {...form.register("targetValue")}
            />
            <FieldError message={form.formState.errors.targetValue?.message} />
          </div>
          <div className="space-y-2">
            <Label htmlFor="unit-name">Unit name</Label>
            <Input id="unit-name" {...form.register("unitName")} />
            <FieldError message={form.formState.errors.unitName?.message} />
          </div>
          <div className="space-y-2">
            <Label htmlFor="unit-symbol">Unit symbol</Label>
            <Input id="unit-symbol" {...form.register("unitSymbol")} />
            <FieldError message={form.formState.errors.unitSymbol?.message} />
          </div>
          <div className="space-y-2">
            <Label htmlFor="unit-dimension">Unit dimension</Label>
            <select
              id="unit-dimension"
              className={selectClassName}
              {...form.register("unitDimension")}
            >
              <option value="count">Count</option>
              <option value="distance">Distance</option>
              <option value="duration">Duration</option>
              <option value="volume">Volume</option>
            </select>
          </div>
        </fieldset>
      ) : null}

      <div className="space-y-2">
        <Label htmlFor="parent-habit">Parent habit (optional)</Label>
        <select
          id="parent-habit"
          className={selectClassName}
          {...form.register("parentHabitId")}
        >
          <option value="">No parent</option>
          {parents.map((parent) => (
            <option key={parent.id} value={parent.id}>
              {parent.name}
            </option>
          ))}
        </select>
      </div>

      <Button type="submit" disabled={form.formState.isSubmitting}>
        {form.formState.isSubmitting ? "Creating…" : "Create habit"}
      </Button>
      <p aria-live="polite" className="text-muted-foreground min-h-5 text-sm">
        {resultMessage}
      </p>
    </form>
  );
}

function toCreateHabitRequest(
  values: HabitCreationValues,
): CreateHabitRequestViewModel {
  const request = getTodayRequest();
  const schedule = toSchedule(values);
  const target: TargetInputViewModel =
    values.trackingMode === "binary"
      ? { kind: "binary" }
      : {
          kind: "measurable",
          value: values.targetValue,
          scale: decimalScale(values.targetValue),
          unitName: values.unitName.trim(),
          unitSymbol: values.unitSymbol.trim(),
          unitDimension: values.unitDimension,
        };

  return {
    kind: values.kind,
    trackingMode: values.trackingMode,
    name: values.name.trim(),
    description: "",
    privateNotes: "",
    icon: "check",
    color: "accent",
    parentHabitId: values.parentHabitId || null,
    schedule,
    timezone: request.profileTimezone,
    weekStart: request.weekStart,
    target,
    startLocalDate: getCurrentLocalDate(),
    endLocalDate: null,
  };
}

function toSchedule(values: HabitCreationValues): ScheduleInputViewModel {
  switch (values.scheduleKind) {
    case "daily":
      return { kind: "daily" };
    case "weekly":
      return { kind: "weekly" };
    case "monthly":
      return { kind: "monthly", day: Number(values.monthlyDay) };
    case "times_per_week":
      return { kind: "times_per_week", quota: Number(values.weeklyQuota) };
    case "selected_weekdays":
      return {
        kind: "selected_weekdays",
        weekdays: values.selectedWeekdays,
      };
  }
}

function decimalScale(value: string): number {
  return value.split(".")[1]?.length ?? 0;
}

function FieldError({ message }: { message: string | undefined }) {
  return message ? (
    <p role="alert" className="text-destructive text-sm font-medium">
      {message}
    </p>
  ) : null;
}
