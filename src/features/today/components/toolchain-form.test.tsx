import axe from "axe-core";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it } from "vitest";

import { useInteractionStore } from "@/app/stores/interaction-store";

import { ToolchainForm } from "./toolchain-form";

describe("ToolchainForm", () => {
  beforeEach(() => {
    useInteractionStore.getState().clearProofMessage();
  });

  it("proves the React Hook Form and Zod pattern", async () => {
    const user = userEvent.setup();
    render(<ToolchainForm />);

    await user.click(screen.getByRole("button", { name: "Validate scaffold" }));
    expect(await screen.findByText("Enter a name.")).toBeInTheDocument();

    await user.type(screen.getByLabelText("Example habit name"), "Read");
    await user.click(screen.getByRole("button", { name: "Validate scaffold" }));

    expect(
      await screen.findByText("Form pattern ready for the habit “Read”."),
    ).toBeInTheDocument();
  });

  it("has no detectable accessibility violations", async () => {
    const { container } = render(<ToolchainForm />);
    const results = await axe.run(container);

    expect(results.violations).toEqual([]);
  });
});
