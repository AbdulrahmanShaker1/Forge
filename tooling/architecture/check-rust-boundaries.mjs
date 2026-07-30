import { spawnSync } from "node:child_process";
import fs from "node:fs";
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
  [
    "forge-domain",
    // Pure value libraries only. Platform, persistence, network, and other
    // Forge-layer crates remain structurally forbidden from the domain.
    new Set(["chrono", "chrono-tz", "uuid"]),
  ],
  ["forge-application", new Set(["forge-domain"])],
  [
    "forge-infrastructure",
    // Clock/entropy and persistence implementations belong in adapters.
    new Set(["chrono", "forge-application", "forge-domain", "sqlx", "uuid"]),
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

const domainRoot = path.join(repositoryRoot, "src-tauri", "src", "domain");
const forbiddenDomainApis = [
  [/\bstd::net\b/u, "standard-library networking"],
  [/\btauri::/u, "Tauri"],
  [/\bsqlx::/u, "SQLx"],
  [/\brusqlite::/u, "rusqlite"],
  [/\bwindows(?:_sys)?::/u, "Windows APIs"],
];

for (const entry of fs.readdirSync(domainRoot, {
  recursive: true,
  withFileTypes: true,
})) {
  if (!entry.isFile() || !entry.name.endsWith(".rs")) {
    continue;
  }

  const sourcePath = path.join(entry.parentPath, entry.name);
  const source = fs.readFileSync(sourcePath, "utf8");
  for (const [pattern, label] of forbiddenDomainApis) {
    if (pattern.test(source)) {
      violations.push(
        `forge-domain: ${path.relative(repositoryRoot, sourcePath)} references forbidden ${label}`,
      );
    }
  }
}

const commandSourcePath = path.join(
  repositoryRoot,
  "src-tauri",
  "src",
  "interface",
  "tauri_commands.rs",
);
const commandSource = fs.readFileSync(commandSourcePath, "utf8");
const declaredCommands = new Set(
  [
    ...commandSource.matchAll(
      /#\[tauri::command\]\s*pub async fn\s+([a-zA-Z0-9_]+)/gu,
    ),
  ].map((match) => match[1]),
);
const allowedCommands = new Set([
  "get_system_status",
  "create_habit",
  "list_current_due_open_occurrences",
  "record_binary_resolution",
  "record_anti_habit_success",
  "record_anti_habit_occurrence",
  "add_measurable_progress",
  "correct_measurable_total",
  "excuse_occurrence",
]);

for (const command of declaredCommands) {
  if (!allowedCommands.has(command)) {
    violations.push(
      `forge-interface: Tauri command "${command}" is not intent-allowlisted`,
    );
  }
}
for (const command of allowedCommands) {
  if (!declaredCommands.has(command)) {
    violations.push(
      `forge-interface: required intent command "${command}" is missing`,
    );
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
