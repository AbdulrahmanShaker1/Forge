# ADR 0001: Runtime persistence

**Status:** Accepted. Forge will use Prisma Schema and Prisma Migrate only at build time to define the SQLite schema and author reviewed SQL migrations, while runtime access will use SQLx in Rust behind application ports; React will never import Prisma Client, and Forge will not package a Node sidecar. SQLx is selected for its asynchronous Tauri integration, SQLite pooling, embedded migrations, and offline query metadata, with WAL, foreign keys, a busy timeout, and short transactions configured by the infrastructure layer.
