import axe from "axe-core";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";

import type { CreateHabitRequestViewModel } from "@/types/generated/create-habit-request-view-model";

import { HabitCreationForm } from "./habit-creation-form";

describe("HabitCreationForm", () => {
  it("validates and submits a measurable X-per-week child habit", async () => {
    const user = userEvent.setup();
    const onCreate = vi.fn<
      (request: CreateHabitRequestViewModel) => Promise<void>
    >(() => Promise.resolve());
    render(
      <HabitCreationForm
        parents={[{ id: "parent-id", name: "Fitness" }]}
        onCreate={onCreate}
      />,
    );

    await user.click(screen.getByRole("button", { name: "Create habit" }));
    expect(await screen.findByText("Enter a habit name.")).toBeInTheDocument();

    await user.type(screen.getByLabelText("Habit name"), "Run");
    await user.selectOptions(
      screen.getByLabelText("Tracking mode"),
      "measurable",
    );
    await user.selectOptions(
      screen.getByLabelText("Schedule"),
      "times_per_week",
    );
    await user.clear(screen.getByLabelText("Target"));
    await user.type(screen.getByLabelText("Target"), "5.0");
    await user.clear(screen.getByLabelText("Unit name"));
    await user.type(screen.getByLabelText("Unit name"), "Kilometres");
    await user.clear(screen.getByLabelText("Unit symbol"));
    await user.type(screen.getByLabelText("Unit symbol"), "km");
    await user.selectOptions(
      screen.getByLabelText("Parent habit (optional)"),
      "parent-id",
    );
    await user.click(screen.getByRole("button", { name: "Create habit" }));

    expect(onCreate).toHaveBeenCalledTimes(1);
    const request = onCreate.mock.calls[0]![0];
    expect(request.kind).toBe("habit");
    expect(request.trackingMode).toBe("measurable");
    expect(request.name).toBe("Run");
    expect(request.parentHabitId).toBe("parent-id");
    expect(request.schedule).toEqual({ kind: "times_per_week", quota: 3 });
    expect(request.target).toEqual({
      kind: "measurable",
      value: "5.0",
      scale: 1,
      unitName: "Kilometres",
      unitSymbol: "km",
      unitDimension: "count",
    });
  });

  it("has no detectable accessibility violations", async () => {
    const { container } = render(
      <HabitCreationForm parents={[]} onCreate={() => Promise.resolve()} />,
    );
    const results = await axe.run(container);

    expect(results.violations).toEqual([]);
  });
});
