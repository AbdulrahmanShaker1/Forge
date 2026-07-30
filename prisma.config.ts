import { defineConfig } from "prisma/config";

export default defineConfig({
  schema: "prisma/schema.prisma",
  migrations: {
    path: "prisma/migrations",
  },
  datasource: {
    // Prisma is an authoring tool only. Forge never ships Prisma Client.
    url: process.env.DATABASE_URL ?? "file:./forge-schema-authoring.db",
  },
});
