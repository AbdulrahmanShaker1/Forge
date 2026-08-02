import { browser, expect } from "@wdio/globals";
import { existsSync, statSync } from "node:fs";
import path from "node:path";

describe("Forge first-launch round trip", () => {
  it("bootstraps local storage before Today becomes interactive", async () => {
    await browser.waitUntil(
      () =>
        browser.execute(
          () => document.querySelector('[data-testid="today-ready"]') !== null,
        ),
      { timeout: 15_000 },
    );
    const readyState = await browser.execute(() => ({
      status: document.querySelector('[data-testid="database-status"]')
        ?.textContent,
      canCreate: Array.from(document.querySelectorAll("button")).some(
        (button) => button.textContent?.trim() === "Create habit",
      ),
    }));

    expect(readyState.status).toBe("SQLite ready · schema 202607300002");
    expect(readyState.canCreate).toBe(true);

    const databasePath = path.join(
      process.env.FORGE_E2E_APP_DATA_DIR!,
      "forge.sqlite3",
    );
    expect(existsSync(databasePath)).toBe(true);
    expect(statSync(databasePath).size).toBeGreaterThan(0);
  });

  it("creates, materializes, and completes a daily binary habit through real IPC", async () => {
    await browser.execute(() => {
      const input = document.querySelector<HTMLInputElement>("#habit-name");
      const valueSetter = Object.getOwnPropertyDescriptor(
        HTMLInputElement.prototype,
        "value",
      )?.set;
      if (!input || !valueSetter) {
        throw new Error("Habit name input is unavailable");
      }
      valueSetter.call(input, "Read a Book");
      input.dispatchEvent(new Event("input", { bubbles: true }));
    });
    await browser.execute(() => {
      document
        .querySelector<HTMLFormElement>('form[aria-label="Create a habit"]')
        ?.requestSubmit();
    });

    await browser.waitUntil(
      () =>
        browser.execute(() =>
          Array.from(document.querySelectorAll("h2")).some(
            (heading) => heading.textContent?.trim() === "Read a Book",
          ),
        ),
      { timeout: 15_000 },
    );
    expect(
      await browser.execute(
        () =>
          document.querySelector('[data-testid="occurrence-state"]')
            ?.textContent,
      ),
    ).toBe("Unknown — no result logged");

    await browser.execute(() => {
      const complete = Array.from(document.querySelectorAll("button")).find(
        (button) => button.textContent?.trim() === "Complete",
      );
      if (!(complete instanceof HTMLButtonElement)) {
        throw new Error("Complete action is unavailable");
      }
      complete.click();
    });
    await browser.waitUntil(
      () =>
        browser.execute(
          () =>
            document.querySelector('[data-testid="occurrence-state"]')
              ?.textContent === "Success",
        ),
      { timeout: 15_000 },
    );
  });
});
