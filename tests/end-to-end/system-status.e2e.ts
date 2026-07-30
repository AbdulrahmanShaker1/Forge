import { $, expect } from "@wdio/globals";
import { existsSync, statSync } from "node:fs";
import path from "node:path";

describe("Phase 0 system status round trip", () => {
  it("displays the schema version read from a freshly migrated SQLite database", async () => {
    const status = await $('[data-testid="database-status"]');

    await status.waitForDisplayed();
    await expect(status).toHaveText("SQLite ready · schema 202607300001");

    const databasePath = path.join(
      process.env.FORGE_E2E_APP_DATA_DIR!,
      "forge.sqlite3",
    );
    expect(existsSync(databasePath)).toBe(true);
    expect(statSync(databasePath).size).toBeGreaterThan(0);
  });
});
