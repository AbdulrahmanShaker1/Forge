# ADR 0016: Migration delivery

**Status:** Accepted. `prisma/schema.prisma` and `prisma/migrations` are the reviewed schema-authoring source, while the same approved SQL is mirrored into `src-tauri/migrations` for embedded SQLx runtime application; a checksum/drift check must fail when the two histories differ, released migrations are immutable, and each application database is backed up before a future migration changes user data.
