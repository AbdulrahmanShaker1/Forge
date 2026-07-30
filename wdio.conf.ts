import path from "node:path";

const repositoryRoot = import.meta.dirname;
const appBinaryPath = path.join(
  repositoryRoot,
  "src-tauri",
  "target",
  "debug",
  "forge.exe",
);
const e2eAppDataDirectory = path.join(
  repositoryRoot,
  "src-tauri",
  "target",
  "e2e-app-data",
);

process.env.FORGE_E2E_APP_DATA_DIR = e2eAppDataDirectory;

export const config: WebdriverIO.Config = {
  runner: "local",
  specs: ["./tests/end-to-end/**/*.e2e.ts"],
  maxInstances: 1,
  capabilities: [
    {
      browserName: "tauri",
    },
  ],
  services: [
    [
      "tauri",
      {
        appBinaryPath,
        driverProvider: "embedded",
      },
    ],
  ],
  framework: "mocha",
  reporters: ["spec"],
  waitforTimeout: 15_000,
  connectionRetryTimeout: 30_000,
  mochaOpts: {
    timeout: 30_000,
  },
};
