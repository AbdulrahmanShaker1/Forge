# Forge

Forge is a desktop-first, offline-first habit tracker built with Tauri,
React, TypeScript, Rust, SQLx, and SQLite.

## Development gates

- `npm run check` runs the fast formatting, type, lint, architecture,
  schema, generated-binding, frontend-test, and Rust gates.
- `npm run check:e2e` builds the debug desktop executable and exercises the
  real React → Tauri → application → SQLx → SQLite round trip.
- `npm run generate:bindings` refreshes committed TypeScript view-model
  bindings from Rust. The normal check fails when generated bindings drift.

The E2E suite uses WebdriverIO's embedded Tauri provider. It requires the
Windows WebView2 runtime and a matching local Microsoft Edge WebDriver; the
service can provision that free driver locally. It does not use a hosted
service, account, paid key, or mocked IPC.

Prisma Schema and Prisma Migrate are build-time schema-authoring tools only.
The shipped application does not include Prisma Client or a Node sidecar;
runtime database access is owned by SQLx in Rust.
