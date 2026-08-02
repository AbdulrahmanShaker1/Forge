import axe from "axe-core";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";

const mutations = vi.hoisted(() => {
  const mutation = () => ({
    mutate: vi.fn(),
    mutateAsync: vi.fn(() => Promise.resolve({ duplicate: false })),
    isPending: false,
    error: null,
  });
  return {
    binary: mutation(),
    antiSuccess: mutation(),
    antiOccurred: mutation(),
    add: mutation(),
    correct: mutation(),
    excuse: mutation(),
  };
});

vi.mock("@/infrastructure/query/core-tracking-queries", () => ({
  useRecordBinaryResolutionMutation: () => mutations.binary,
  useRecordAntiHabitSuccessMutation: () => mutations.antiSuccess,
  useRecordAntiHabitOccurrenceMutation: () => mutations.antiOccurred,
  useAddMeasurableProgressMutation: () => mutations.add,
  useCorrectMeasurableTotalMutation: () => mutations.correct,
  useExcuseOccurrenceMutation: () => mutations.excuse,
}));

import { OccurrenceList } from "./occurrence-list";

const measurableOccurrence = {
  occurrenceId: "occurrence-measurable",
  habitId: "habit-measurable",
  habitName: "Run",
  habitKind: "habit",
  trackingMode: "measurable",
  effectiveLocalDate: "2026-08-02",
  windowStartsAt: "2026-08-02T00:00:00.000Z",
  windowEndsAt: "2026-08-03T00:00:00.000Z",
  state: "partial",
  standing: "on_track",
  resolvedTotal: "2.0",
  requiredTotal: "8.0",
  successfulBinaryUnits: 0,
  requiredBinaryUnits: null,
  unitSymbol: "km",
};

const antiHabitOccurrence = {
  occurrenceId: "occurrence-anti",
  habitId: "habit-anti",
  habitName: "No smoking",
  habitKind: "anti_habit",
  trackingMode: "binary",
  effectiveLocalDate: "2026-08-02",
  windowStartsAt: "2026-08-02T00:00:00.000Z",
  windowEndsAt: "2026-08-03T00:00:00.000Z",
  state: "unknown",
  standing: "on_track",
  resolvedTotal: "0",
  requiredTotal: null,
  successfulBinaryUnits: 0,
  requiredBinaryUnits: 1,
  unitSymbol: null,
};

describe("OccurrenceList", () => {
  it("shows exact evidence and keeps add and correction as separate intents", async () => {
    const user = userEvent.setup();
    render(<OccurrenceList occurrences={[measurableOccurrence]} />);

    expect(screen.getByTestId("measured-progress")).toHaveTextContent(
      "2.0 km / 8.0 km",
    );
    expect(screen.getByTestId("occurrence-state")).toHaveTextContent("Partial");

    await user.type(screen.getByLabelText("Add progress km"), "1.0");
    await user.click(screen.getByRole("button", { name: "Add" }));
    expect(mutations.add.mutateAsync).toHaveBeenCalledWith(
      expect.objectContaining({ value: "1.0", scale: 1 }),
    );

    await user.type(screen.getByLabelText("Correct total km"), "4.0");
    await user.click(screen.getByRole("button", { name: "Correct" }));
    expect(mutations.correct.mutateAsync).toHaveBeenCalledWith(
      expect.objectContaining({ value: "4.0", scale: 1 }),
    );
  });

  it("provides explicit anti-habit and excusal actions", async () => {
    const user = userEvent.setup();
    const { container } = render(
      <OccurrenceList occurrences={[antiHabitOccurrence]} />,
    );

    expect(screen.getByTestId("occurrence-state")).toHaveTextContent(
      "Unknown — no result logged",
    );
    await user.click(screen.getByRole("button", { name: "Success" }));
    await user.click(screen.getByRole("button", { name: "Occurred" }));
    await user.click(screen.getByRole("button", { name: "Excuse" }));

    expect(mutations.antiSuccess.mutate).toHaveBeenCalledTimes(1);
    expect(mutations.antiOccurred.mutate).toHaveBeenCalledTimes(1);
    expect(mutations.excuse.mutate).toHaveBeenCalledTimes(1);
    expect((await axe.run(container)).violations).toEqual([]);
  });
});
