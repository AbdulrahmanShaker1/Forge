import { rm } from "node:fs/promises";
import path from "node:path";

const repositoryRoot = path.resolve(import.meta.dirname, "../..");
const tauriTargetDirectory = path.join(repositoryRoot, "src-tauri", "target");
const e2eDataDirectory = path.join(tauriTargetDirectory, "e2e-app-data");

if (path.dirname(e2eDataDirectory) !== tauriTargetDirectory) {
  throw new Error("Refusing to clean an E2E path outside src-tauri/target.");
}

await rm(e2eDataDirectory, { recursive: true, force: true });
process.stdout.write("Prepared fresh E2E app-data directory.\n");
