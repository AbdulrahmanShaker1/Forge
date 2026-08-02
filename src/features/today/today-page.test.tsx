import axe from "axe-core";
import { render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import type { OccurrenceViewModel } from "@/types/generated/occurrence-view-model";

type MockCurrentOccurrences = {
  isPending: boolean;
  isError: boolean;
  data: Array<OccurrenceViewModel>;
  refetch: () => Promise<void>;
};

const mocks = vi.hoisted(() => ({
  currentOccurrences: vi.fn<() => MockCurrentOccurrences>(),
  createHabit: vi.fn(() => Promise.resolve()),
}));

vi.mock("@/infrastructure/query/core-tracking-queries", () => ({
  useCurrentOccurrencesQuery: () => mocks.currentOccurrences(),
  useCreateHabitMutation: () => ({ mutateAsync: mocks.createHabit }),
}));

vi.mock("@/features/today/components/database-status", () => ({
  DatabaseStatus: () => <p>SQLite ready</p>,
}));

import { TodayPage } from "./today-page";

describe("TodayPage", () => {
  it("does not mount editing controls before first-launch bootstrap completes", () => {
    mocks.currentOccurrences.mockReturnValue({
      isPending: true,
      isError: false,
      data: [],
      refetch: () => Promise.resolve(),
    });

    render(<TodayPage />);

    expect(
      screen.getByText("Preparing your local Forge workspace…"),
    ).toBeInTheDocument();
    expect(
      screen.queryByRole("button", { name: "Create habit" }),
    ).not.toBeInTheDocument();
  });

  it("renders the ready state without accessibility violations", async () => {
    mocks.currentOccurrences.mockReturnValue({
      isPending: false,
      isError: false,
      data: [],
      refetch: () => Promise.resolve(),
    });

    const { container } = render(<TodayPage />);
    expect(screen.getByTestId("today-ready")).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: "Create habit" }),
    ).toBeInTheDocument();

    const results = await axe.run(container);
    expect(results.violations).toEqual([]);
  });
});
