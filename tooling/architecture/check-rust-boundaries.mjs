import { spawnSync } from "node:child_process";
import path from "node:path";
import process from "node:process";

const repositoryRoot = path.resolve(import.meta.dirname, "../..");
const manifestPath = path.join(repositoryRoot, "src-tauri", "Cargo.toml");
const cargo = spawnSync(
  process.platform === "win32" ? "cargo.exe" : "cargo",
  [
    "metadata",
    "--format-version",
    "1",
    "--no-deps",
    "--manifest-path",
    manifestPath,
  ],
  {
    cwd: repositoryRoot,
    encoding: "utf8",
  },
);

if (cargo.status !== 0) {
  process.stderr.write(
    cargo.stderr ||
      cargo.error?.message ||
      "cargo metadata failed without diagnostic output.",
  );
  process.exit(cargo.status ?? 1);
}

const metadata = JSON.parse(cargo.stdout);
const allowedNormalDependencies = new Map([
  ["forge-domain", new Set()],
  ["forge-application", new Set(["forge-domain"])],
  [
    "forge-infrastructure",
    new Set(["forge-application", "forge-domain", "sqlx"]),
  ],
  [
    "forge-interface",
    new Set(["forge-application", "serde", "tauri", "ts-rs"]),
  ],
  [
    "forge",
    new Set([
      "forge-infrastructure",
      "forge-interface",
      "tauri",
      "tauri-plugin-wdio-webdriver",
    ]),
  ],
]);

const violations = [];

for (const [packageName, allowedDependencies] of allowedNormalDependencies) {
  const cargoPackage = metadata.packages.find(
    (candidate) => candidate.name === packageName,
  );

  if (!cargoPackage) {
    violations.push(`${packageName}: required architecture package is missing`);
    continue;
  }

  const normalDependencies = cargoPackage.dependencies
    .filter((dependency) => dependency.kind === null)
    .map((dependency) => dependency.name);

  for (const dependency of normalDependencies) {
    if (!allowedDependencies.has(dependency)) {
      violations.push(
        `${packageName}: direct dependency "${dependency}" is forbidden`,
      );
    }
  }
}

if (violations.length > 0) {
  process.stderr.write(
    `Rust architecture boundary violations:\n${violations
      .map((violation) => `- ${violation}`)
      .join("\n")}\n`,
  );
  process.exit(1);
}

process.stdout.write("Rust architecture boundaries are valid.\n");
