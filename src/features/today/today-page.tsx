import {
  Button,
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui";
import {
  HabitCreationForm,
  type ParentOption,
} from "@/features/today/components/habit-creation-form";
import { OccurrenceList } from "@/features/today/components/occurrence-list";
import { DatabaseStatus } from "@/features/today/components/database-status";
import { getTodayRequest } from "@/features/today/today-context";
import {
  useCreateHabitMutation,
  useCurrentOccurrencesQuery,
} from "@/infrastructure/query/core-tracking-queries";
import { MotionSurface } from "@/styles/motion/motion-provider";
import type { OccurrenceViewModel } from "@/types/generated/occurrence-view-model";
import { useMemo } from "react";

export function TodayPage() {
  const todayRequest = useMemo(() => getTodayRequest(), []);
  const occurrences = useCurrentOccurrencesQuery(todayRequest);

  if (occurrences.isPending) {
    return <TodayLoadingState />;
  }

  if (occurrences.isError) {
    return (
      <main className="bg-background text-foreground min-h-screen px-12 py-10">
        <div className="mx-auto max-w-3xl space-y-4" role="alert">
          <h1 className="text-2xl font-semibold">
            Forge could not start Today
          </h1>
          <p className="text-muted-foreground">
            Local profile and habit data could not be prepared. No editing
            controls are available yet.
          </p>
          <Button type="button" onClick={() => void occurrences.refetch()}>
            Retry startup
          </Button>
        </div>
      </main>
    );
  }

  return <TodayReadyContent occurrences={occurrences.data} />;
}

function TodayLoadingState() {
  return (
    <main className="bg-background text-foreground min-h-screen px-12 py-10">
      <div className="mx-auto max-w-3xl space-y-3" role="status">
        <p className="text-primary text-sm font-medium tracking-wide">
          Into the Forge
        </p>
        <h1 className="text-4xl font-semibold tracking-tight">Today</h1>
        <p className="text-muted-foreground">
          Preparing your local Forge workspace…
        </p>
      </div>
    </main>
  );
}

function TodayReadyContent({
  occurrences,
}: {
  occurrences: Array<OccurrenceViewModel>;
}) {
  const createHabit = useCreateHabitMutation();
  const parents = parentOptions(occurrences);

  return (
    <main
      className="bg-background text-foreground min-h-screen px-12 py-10"
      data-testid="today-ready"
    >
      <MotionSurface className="mx-auto max-w-3xl space-y-8">
        <header className="space-y-2">
          <p className="text-primary text-sm font-medium tracking-wide">
            Into the Forge
          </p>
          <h1 className="text-4xl font-semibold tracking-tight">Today</h1>
          <p className="text-muted-foreground max-w-2xl">
            Create a habit, review its current obligation, and record explicit
            evidence.
          </p>
        </header>

        <Card>
          <CardHeader>
            <CardTitle>System status</CardTitle>
          </CardHeader>
          <CardContent>
            <DatabaseStatus />
          </CardContent>
        </Card>

        <Card>
          <CardHeader>
            <CardTitle>Create habit</CardTitle>
            <CardDescription>
              Phase 1 supports daily, weekly, monthly, X-per-week, and
              selected-weekday schedules.
            </CardDescription>
          </CardHeader>
          <CardContent>
            <HabitCreationForm
              parents={parents}
              onCreate={async (request) => {
                await createHabit.mutateAsync(request);
              }}
            />
          </CardContent>
        </Card>

        <section
          aria-labelledby="current-occurrences-heading"
          className="space-y-4"
        >
          <div>
            <h2
              id="current-occurrences-heading"
              className="text-2xl font-semibold"
            >
              Due and open now
            </h2>
            <p className="text-muted-foreground text-sm">
              Unknown means no result has been logged; Forge never infers
              anti-habit success from silence.
            </p>
          </div>
          <OccurrenceList occurrences={occurrences} />
        </section>
      </MotionSurface>
    </main>
  );
}

function parentOptions(
  occurrences: Array<OccurrenceViewModel>,
): Array<ParentOption> {
  return Array.from(
    new Map(
      occurrences.map((occurrence) => [
        occurrence.habitId,
        { id: occurrence.habitId, name: occurrence.habitName },
      ]),
    ).values(),
  );
}
