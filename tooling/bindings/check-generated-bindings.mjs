import { mkdtemp, readdir, readFile, rm } from "node:fs/promises";
import os from "node:os";
import path from "node:path";
import process from "node:process";
import { spawnSync } from "node:child_process";

const repositoryRoot = path.resolve(import.meta.dirname, "../..");
const committedDirectory = path.join(
  repositoryRoot,
  "src",
  "types",
  "generated",
);
const generatedDirectory = await mkdtemp(
  path.join(os.tmpdir(), "forge-bindings-"),
);

try {
  const cargo = spawnSync(
    process.platform === "win32" ? "cargo.exe" : "cargo",
    [
      "run",
      "--quiet",
      "--manifest-path",
      path.join(repositoryRoot, "src-tauri", "Cargo.toml"),
      "--package",
      "forge-interface",
      "--example",
      "export_bindings",
      "--",
      generatedDirectory,
    ],
    {
      cwd: repositoryRoot,
      encoding: "utf8",
    },
  );

  if (cargo.status !== 0) {
    throw new Error(
      cargo.stderr ||
        cargo.error?.message ||
        "binding generation failed without diagnostic output.",
    );
  }

  const prettier = spawnSync(
    process.execPath,
    [
      path.join(
        repositoryRoot,
        "node_modules",
        "prettier",
        "bin",
        "prettier.cjs",
      ),
      "--write",
      path.join(generatedDirectory, "*.ts"),
    ],
    {
      cwd: repositoryRoot,
      encoding: "utf8",
    },
  );

  if (prettier.status !== 0) {
    throw new Error(
      prettier.stderr ||
        prettier.error?.message ||
        "generated binding formatting failed without diagnostic output.",
    );
  }

  const [generatedFiles, committedFiles] = await Promise.all([
    readdir(generatedDirectory),
    readdir(committedDirectory),
  ]);

  const expectedFiles = [...generatedFiles].sort();
  const actualFiles = [...committedFiles].sort();

  if (JSON.stringify(expectedFiles) !== JSON.stringify(actualFiles)) {
    throw new Error(
      `Generated binding file set differs.\nExpected: ${expectedFiles.join(
        ", ",
      )}\nCommitted: ${actualFiles.join(", ")}\n`,
    );
  }

  const mismatches = [];

  for (const fileName of expectedFiles) {
    const [generated, committed] = await Promise.all([
      readFile(path.join(generatedDirectory, fileName), "utf8"),
      readFile(path.join(committedDirectory, fileName), "utf8"),
    ]);

    if (generated !== committed) {
      mismatches.push(fileName);
    }
  }

  if (mismatches.length > 0) {
    throw new Error(
      `Generated bindings are stale: ${mismatches.join(", ")}\n`,
    );
  }

  process.stdout.write(
    `Generated TypeScript bindings are current (${expectedFiles.length} file${
      expectedFiles.length === 1 ? "" : "s"
    }).\n`,
  );
} catch (error) {
  process.stderr.write(
    error instanceof Error ? `${error.message.trimEnd()}\n` : `${error}\n`,
  );
  process.exitCode = 1;
} finally {
  await rm(generatedDirectory, { recursive: true, force: true });
}
