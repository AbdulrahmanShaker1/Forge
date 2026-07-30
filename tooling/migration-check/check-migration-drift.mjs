import { createHash } from "node:crypto";
import { readdir, readFile } from "node:fs/promises";
import path from "node:path";
import process from "node:process";

const repositoryRoot = path.resolve(import.meta.dirname, "../..");
const prismaMigrationsDirectory = path.join(
  repositoryRoot,
  "prisma",
  "migrations",
);
const sqlxMigrationsDirectory = path.join(
  repositoryRoot,
  "src-tauri",
  "migrations",
);

const prismaEntries = await readdir(prismaMigrationsDirectory, {
  withFileTypes: true,
});
const sqlxEntries = await readdir(sqlxMigrationsDirectory, {
  withFileTypes: true,
});

const prismaMigrations = new Map(
  prismaEntries
    .filter((entry) => entry.isDirectory())
    .map((entry) => [
      entry.name,
      path.join(prismaMigrationsDirectory, entry.name, "migration.sql"),
    ]),
);
const sqlxMigrations = new Map(
  sqlxEntries
    .filter((entry) => entry.isFile() && entry.name.endsWith(".sql"))
    .map((entry) => [
      entry.name.slice(0, -".sql".length),
      path.join(sqlxMigrationsDirectory, entry.name),
    ]),
);

const allMigrationNames = new Set([
  ...prismaMigrations.keys(),
  ...sqlxMigrations.keys(),
]);
const violations = [];

function checksum(content) {
  return createHash("sha256").update(content).digest("hex");
}

for (const migrationName of [...allMigrationNames].sort()) {
  const prismaPath = prismaMigrations.get(migrationName);
  const sqlxPath = sqlxMigrations.get(migrationName);

  if (!prismaPath) {
    violations.push(
      `${migrationName}: exists in SQLx history but not Prisma history`,
    );
    continue;
  }

  if (!sqlxPath) {
    violations.push(
      `${migrationName}: exists in Prisma history but not SQLx history`,
    );
    continue;
  }

  const [prismaSql, sqlxSql] = await Promise.all([
    readFile(prismaPath),
    readFile(sqlxPath),
  ]);

  if (checksum(prismaSql) !== checksum(sqlxSql)) {
    violations.push(`${migrationName}: Prisma and SQLx SQL checksums differ`);
  }
}

if (violations.length > 0) {
  process.stderr.write(
    `Migration history drift detected:\n${violations
      .map((violation) => `- ${violation}`)
      .join("\n")}\n`,
  );
  process.exit(1);
}

process.stdout.write(
  `Migration histories match (${prismaMigrations.size} migration${
    prismaMigrations.size === 1 ? "" : "s"
  }).\n`,
);
