-- Phase 0 infrastructure metadata only. Product-domain tables begin in Phase 1.
CREATE TABLE "schema_metadata" (
    "version" BIGINT NOT NULL PRIMARY KEY,
    "applied_at_utc" DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
);

INSERT INTO "schema_metadata" ("version") VALUES (202607300001);
