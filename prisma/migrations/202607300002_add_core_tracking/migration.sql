-- Phase 1C canonical habit, schedule, occurrence, and progress storage.
-- Revision rows are immutable. A NULL effective_to_local_date means
-- "until the next revision starts"; repositories derive the closed range
-- from the next effective_from_local_date without rewriting the prior row.

CREATE TABLE "user_profile" (
    "id" TEXT NOT NULL PRIMARY KEY,
    "display_name" TEXT NOT NULL,
    "locale" TEXT NOT NULL,
    "timezone" TEXT NOT NULL,
    "week_start" INTEGER NOT NULL CHECK ("week_start" BETWEEN 0 AND 6),
    "created_at_utc" DATETIME NOT NULL,
    "updated_at_utc" DATETIME NOT NULL,
    "originating_device_id" TEXT NOT NULL,
    "revision" INTEGER NOT NULL DEFAULT 1 CHECK ("revision" > 0),
    "sync_state" TEXT NOT NULL DEFAULT 'local',
    "tombstoned_at_utc" DATETIME
);

CREATE TABLE "workspace" (
    "id" TEXT NOT NULL PRIMARY KEY,
    "owner_profile_id" TEXT NOT NULL,
    "name" TEXT NOT NULL CHECK (length(trim("name")) > 0),
    "created_at_utc" DATETIME NOT NULL,
    "updated_at_utc" DATETIME NOT NULL,
    "originating_device_id" TEXT NOT NULL,
    "revision" INTEGER NOT NULL DEFAULT 1 CHECK ("revision" > 0),
    "sync_state" TEXT NOT NULL DEFAULT 'local',
    "tombstoned_at_utc" DATETIME,
    CONSTRAINT "workspace_owner_profile_id_fkey"
        FOREIGN KEY ("owner_profile_id") REFERENCES "user_profile" ("id")
        ON DELETE RESTRICT ON UPDATE CASCADE
);

CREATE TABLE "category" (
    "id" TEXT NOT NULL PRIMARY KEY,
    "workspace_id" TEXT NOT NULL,
    "name" TEXT NOT NULL CHECK (length(trim("name")) > 0),
    "icon" TEXT NOT NULL,
    "color_token" TEXT NOT NULL,
    "description" TEXT NOT NULL,
    "display_order" INTEGER NOT NULL,
    "archived_at_utc" DATETIME,
    "created_at_utc" DATETIME NOT NULL,
    "updated_at_utc" DATETIME NOT NULL,
    "originating_device_id" TEXT NOT NULL,
    "revision" INTEGER NOT NULL DEFAULT 1 CHECK ("revision" > 0),
    "sync_state" TEXT NOT NULL DEFAULT 'local',
    "tombstoned_at_utc" DATETIME,
    CONSTRAINT "category_workspace_id_fkey"
        FOREIGN KEY ("workspace_id") REFERENCES "workspace" ("id")
        ON DELETE RESTRICT ON UPDATE CASCADE
);

CREATE TABLE "habit" (
    "id" TEXT NOT NULL PRIMARY KEY,
    "workspace_id" TEXT NOT NULL,
    "category_id" TEXT NOT NULL,
    "parent_habit_id" TEXT,
    "kind" TEXT NOT NULL CHECK ("kind" IN ('habit', 'anti_habit')),
    "tracking_mode" TEXT NOT NULL CHECK ("tracking_mode" IN ('binary', 'measurable')),
    "name" TEXT NOT NULL CHECK (length(trim("name")) > 0),
    "description" TEXT NOT NULL,
    "private_notes" TEXT NOT NULL,
    "icon" TEXT NOT NULL,
    "color" TEXT NOT NULL,
    "start_local_date" DATETIME NOT NULL,
    "end_local_date" DATETIME,
    "display_order" INTEGER NOT NULL,
    "archived_effective_date" DATETIME,
    "archived_at_utc" DATETIME,
    "tombstoned_effective_date" DATETIME,
    "tombstoned_at_utc" DATETIME,
    "created_at_utc" DATETIME NOT NULL,
    "updated_at_utc" DATETIME NOT NULL,
    "originating_device_id" TEXT NOT NULL,
    "revision" INTEGER NOT NULL DEFAULT 1 CHECK ("revision" > 0),
    "sync_state" TEXT NOT NULL DEFAULT 'local',
    CHECK ("end_local_date" IS NULL OR "end_local_date" >= "start_local_date"),
    CHECK (("archived_effective_date" IS NULL) = ("archived_at_utc" IS NULL)),
    CHECK (("tombstoned_effective_date" IS NULL) = ("tombstoned_at_utc" IS NULL)),
    CHECK ("parent_habit_id" IS NULL OR "parent_habit_id" <> "id"),
    CONSTRAINT "habit_workspace_id_fkey"
        FOREIGN KEY ("workspace_id") REFERENCES "workspace" ("id")
        ON DELETE RESTRICT ON UPDATE CASCADE,
    CONSTRAINT "habit_category_id_fkey"
        FOREIGN KEY ("category_id") REFERENCES "category" ("id")
        ON DELETE RESTRICT ON UPDATE CASCADE,
    CONSTRAINT "habit_parent_habit_id_fkey"
        FOREIGN KEY ("parent_habit_id") REFERENCES "habit" ("id")
        ON DELETE RESTRICT ON UPDATE CASCADE
);

CREATE TABLE "schedule_revision" (
    "id" TEXT NOT NULL PRIMARY KEY,
    "habit_id" TEXT NOT NULL,
    "kind" TEXT NOT NULL CHECK (
        "kind" IN ('daily', 'weekly', 'monthly', 'times_per_week', 'selected_weekdays')
    ),
    "interval_count" INTEGER NOT NULL DEFAULT 1 CHECK ("interval_count" = 1),
    "weekdays_mask" INTEGER,
    "week_start" INTEGER NOT NULL CHECK ("week_start" BETWEEN 0 AND 6),
    "month_day" INTEGER,
    "weekly_quota" INTEGER,
    "timezone" TEXT NOT NULL CHECK (length(trim("timezone")) > 0),
    "effective_from_local_date" DATETIME NOT NULL,
    "effective_to_local_date" DATETIME,
    "recorded_at_utc" DATETIME NOT NULL,
    "actor_id" TEXT NOT NULL,
    "actor_kind" TEXT NOT NULL,
    "source" TEXT NOT NULL,
    "operation_id" TEXT NOT NULL,
    "originating_device_id" TEXT NOT NULL,
    "revision" INTEGER NOT NULL DEFAULT 1 CHECK ("revision" > 0),
    "sync_state" TEXT NOT NULL DEFAULT 'local',
    "tombstoned_at_utc" DATETIME,
    CHECK (
        "effective_to_local_date" IS NULL
        OR "effective_to_local_date" > "effective_from_local_date"
    ),
    CHECK (
        ("kind" IN ('daily', 'weekly')
            AND "weekdays_mask" IS NULL
            AND "month_day" IS NULL
            AND "weekly_quota" IS NULL)
        OR ("kind" = 'monthly'
            AND "weekdays_mask" IS NULL
            AND "month_day" BETWEEN 1 AND 31
            AND "weekly_quota" IS NULL)
        OR ("kind" = 'times_per_week'
            AND "weekdays_mask" IS NULL
            AND "month_day" IS NULL
            AND "weekly_quota" BETWEEN 1 AND 7)
        OR ("kind" = 'selected_weekdays'
            AND "weekdays_mask" BETWEEN 1 AND 127
            AND "month_day" IS NULL
            AND "weekly_quota" IS NULL)
    ),
    CONSTRAINT "schedule_revision_habit_id_fkey"
        FOREIGN KEY ("habit_id") REFERENCES "habit" ("id")
        ON DELETE RESTRICT ON UPDATE CASCADE
);

CREATE TABLE "unit_definition" (
    "id" TEXT NOT NULL PRIMARY KEY,
    "workspace_id" TEXT,
    "name" TEXT NOT NULL CHECK (length(trim("name")) > 0),
    "symbol" TEXT NOT NULL,
    "decimal_scale" INTEGER NOT NULL CHECK ("decimal_scale" BETWEEN 0 AND 18),
    "dimension" TEXT NOT NULL,
    "is_global" BOOLEAN NOT NULL DEFAULT false,
    "created_at_utc" DATETIME NOT NULL,
    "updated_at_utc" DATETIME NOT NULL,
    "originating_device_id" TEXT NOT NULL,
    "revision" INTEGER NOT NULL DEFAULT 1 CHECK ("revision" > 0),
    "sync_state" TEXT NOT NULL DEFAULT 'local',
    "tombstoned_at_utc" DATETIME,
    CHECK (
        ("is_global" = 1 AND "workspace_id" IS NULL)
        OR ("is_global" = 0 AND "workspace_id" IS NOT NULL)
    ),
    CONSTRAINT "unit_definition_workspace_id_fkey"
        FOREIGN KEY ("workspace_id") REFERENCES "workspace" ("id")
        ON DELETE RESTRICT ON UPDATE CASCADE
);

CREATE TABLE "target_revision" (
    "id" TEXT NOT NULL PRIMARY KEY,
    "habit_id" TEXT NOT NULL,
    "target_kind" TEXT NOT NULL CHECK ("target_kind" IN ('binary', 'measurable')),
    "target_scaled_integer" BIGINT,
    "target_scale" INTEGER,
    "unit_id" TEXT,
    "aggregation_mode" TEXT NOT NULL DEFAULT 'per_occurrence'
        CHECK ("aggregation_mode" = 'per_occurrence'),
    "effective_from_local_date" DATETIME NOT NULL,
    "effective_to_local_date" DATETIME,
    "recorded_at_utc" DATETIME NOT NULL,
    "actor_id" TEXT NOT NULL,
    "actor_kind" TEXT NOT NULL,
    "source" TEXT NOT NULL,
    "operation_id" TEXT NOT NULL,
    "originating_device_id" TEXT NOT NULL,
    "revision" INTEGER NOT NULL DEFAULT 1 CHECK ("revision" > 0),
    "sync_state" TEXT NOT NULL DEFAULT 'local',
    "tombstoned_at_utc" DATETIME,
    CHECK (
        "effective_to_local_date" IS NULL
        OR "effective_to_local_date" > "effective_from_local_date"
    ),
    CHECK (
        ("target_kind" = 'binary'
            AND "target_scaled_integer" IS NULL
            AND "target_scale" IS NULL
            AND "unit_id" IS NULL)
        OR ("target_kind" = 'measurable'
            AND "target_scaled_integer" IS NOT NULL
            AND "target_scaled_integer" > 0
            AND "target_scale" BETWEEN 0 AND 18
            AND "unit_id" IS NOT NULL)
    ),
    CONSTRAINT "target_revision_habit_id_fkey"
        FOREIGN KEY ("habit_id") REFERENCES "habit" ("id")
        ON DELETE RESTRICT ON UPDATE CASCADE,
    CONSTRAINT "target_revision_unit_id_fkey"
        FOREIGN KEY ("unit_id") REFERENCES "unit_definition" ("id")
        ON DELETE RESTRICT ON UPDATE CASCADE
);

CREATE TABLE "habit_revision" (
    "id" TEXT NOT NULL PRIMARY KEY,
    "habit_id" TEXT NOT NULL,
    "effective_from_date" DATETIME NOT NULL,
    "recorded_at_utc" DATETIME NOT NULL,
    "schedule_revision_id" TEXT NOT NULL,
    "target_revision_id" TEXT NOT NULL,
    "changed_fields_json" TEXT NOT NULL CHECK (json_valid("changed_fields_json")),
    "actor_id" TEXT NOT NULL,
    "actor_kind" TEXT NOT NULL,
    "source" TEXT NOT NULL,
    "operation_id" TEXT NOT NULL,
    "originating_device_id" TEXT NOT NULL,
    "revision" INTEGER NOT NULL DEFAULT 1 CHECK ("revision" > 0),
    "sync_state" TEXT NOT NULL DEFAULT 'local',
    "tombstoned_at_utc" DATETIME,
    CONSTRAINT "habit_revision_habit_id_fkey"
        FOREIGN KEY ("habit_id") REFERENCES "habit" ("id")
        ON DELETE RESTRICT ON UPDATE CASCADE,
    CONSTRAINT "habit_revision_schedule_revision_id_fkey"
        FOREIGN KEY ("schedule_revision_id") REFERENCES "schedule_revision" ("id")
        ON DELETE RESTRICT ON UPDATE CASCADE,
    CONSTRAINT "habit_revision_target_revision_id_fkey"
        FOREIGN KEY ("target_revision_id") REFERENCES "target_revision" ("id")
        ON DELETE RESTRICT ON UPDATE CASCADE
);

CREATE TABLE "occurrence" (
    "id" TEXT NOT NULL PRIMARY KEY,
    "habit_id" TEXT NOT NULL,
    "schedule_revision_id" TEXT NOT NULL,
    "target_revision_id" TEXT NOT NULL,
    "window_start_utc" DATETIME NOT NULL,
    "window_end_utc" DATETIME NOT NULL,
    "effective_local_date" DATETIME NOT NULL,
    "local_period_key" TEXT NOT NULL,
    "schedule_timezone" TEXT NOT NULL,
    "required_kind" TEXT NOT NULL CHECK ("required_kind" IN ('binary', 'measurable')),
    "required_scaled_integer" BIGINT,
    "required_scale" INTEGER,
    "required_binary_units" INTEGER,
    "minimum_distinct_dates" INTEGER,
    "status_cache" TEXT NOT NULL DEFAULT 'unknown' CHECK (
        "status_cache" IN (
            'unknown', 'partial', 'success', 'explicit_failure',
            'anti_habit_occurred', 'excused'
        )
    ),
    "generated_at_utc" DATETIME NOT NULL,
    "projection_revision" INTEGER NOT NULL DEFAULT 0 CHECK ("projection_revision" >= 0),
    "originating_device_id" TEXT NOT NULL,
    "revision" INTEGER NOT NULL DEFAULT 1 CHECK ("revision" > 0),
    "sync_state" TEXT NOT NULL DEFAULT 'local',
    "tombstoned_at_utc" DATETIME,
    CHECK ("window_end_utc" > "window_start_utc"),
    CHECK (
        ("required_kind" = 'binary'
            AND "required_scaled_integer" IS NULL
            AND "required_scale" IS NULL
            AND "required_binary_units" BETWEEN 1 AND 7)
        OR ("required_kind" = 'measurable'
            AND "required_scaled_integer" IS NOT NULL
            AND "required_scaled_integer" > 0
            AND "required_scale" BETWEEN 0 AND 18
            AND "required_binary_units" IS NULL)
    ),
    CHECK (
        "minimum_distinct_dates" IS NULL
        OR "minimum_distinct_dates" BETWEEN 1 AND 7
    ),
    CONSTRAINT "occurrence_habit_id_fkey"
        FOREIGN KEY ("habit_id") REFERENCES "habit" ("id")
        ON DELETE RESTRICT ON UPDATE CASCADE,
    CONSTRAINT "occurrence_schedule_revision_id_fkey"
        FOREIGN KEY ("schedule_revision_id") REFERENCES "schedule_revision" ("id")
        ON DELETE RESTRICT ON UPDATE CASCADE,
    CONSTRAINT "occurrence_target_revision_id_fkey"
        FOREIGN KEY ("target_revision_id") REFERENCES "target_revision" ("id")
        ON DELETE RESTRICT ON UPDATE CASCADE
);

CREATE TABLE "occurrence_note" (
    "id" TEXT NOT NULL PRIMARY KEY,
    "occurrence_id" TEXT NOT NULL UNIQUE,
    "plaintext_content" TEXT,
    "encrypted_content" TEXT,
    "created_at_utc" DATETIME NOT NULL,
    "updated_at_utc" DATETIME NOT NULL,
    "actor_id" TEXT NOT NULL,
    "actor_kind" TEXT NOT NULL,
    "originating_device_id" TEXT NOT NULL,
    "revision" INTEGER NOT NULL DEFAULT 1 CHECK ("revision" > 0),
    "sync_state" TEXT NOT NULL DEFAULT 'local',
    "tombstoned_at_utc" DATETIME,
    CHECK (
        ("plaintext_content" IS NOT NULL AND "encrypted_content" IS NULL)
        OR ("plaintext_content" IS NULL AND "encrypted_content" IS NOT NULL)
    ),
    CONSTRAINT "occurrence_note_occurrence_id_fkey"
        FOREIGN KEY ("occurrence_id") REFERENCES "occurrence" ("id")
        ON DELETE RESTRICT ON UPDATE CASCADE
);

CREATE TABLE "progress_event" (
    "id" TEXT NOT NULL PRIMARY KEY,
    "occurrence_id" TEXT NOT NULL,
    "habit_id" TEXT NOT NULL,
    "event_kind" TEXT NOT NULL CHECK (
        "event_kind" IN (
            'binary_completed', 'binary_incomplete',
            'anti_habit_success', 'anti_habit_occurred',
            'measurable_added', 'measurable_total_corrected',
            'excused', 'excusal_revoked', 'retracted'
        )
    ),
    "amount_scaled_integer" BIGINT,
    "amount_scale" INTEGER,
    "effective_local_date" DATETIME NOT NULL,
    "recorded_at_utc" DATETIME NOT NULL,
    "actor_id" TEXT NOT NULL,
    "actor_kind" TEXT NOT NULL,
    "device_id" TEXT NOT NULL,
    "source" TEXT NOT NULL,
    "note_id" TEXT,
    "supersedes_id" TEXT,
    "operation_id" TEXT NOT NULL UNIQUE,
    "sync_operation_id" TEXT UNIQUE,
    "revision" INTEGER NOT NULL DEFAULT 1 CHECK ("revision" > 0),
    "sync_state" TEXT NOT NULL DEFAULT 'local',
    "tombstoned_at_utc" DATETIME,
    CHECK (
        ("event_kind" IN ('measurable_added', 'measurable_total_corrected')
            AND "amount_scaled_integer" IS NOT NULL
            AND "amount_scale" BETWEEN 0 AND 18)
        OR ("event_kind" NOT IN ('measurable_added', 'measurable_total_corrected')
            AND "amount_scaled_integer" IS NULL
            AND "amount_scale" IS NULL)
    ),
    CHECK (
        ("event_kind" = 'retracted' AND "supersedes_id" IS NOT NULL)
        OR ("event_kind" <> 'retracted')
    ),
    CONSTRAINT "progress_event_occurrence_id_fkey"
        FOREIGN KEY ("occurrence_id") REFERENCES "occurrence" ("id")
        ON DELETE RESTRICT ON UPDATE CASCADE,
    CONSTRAINT "progress_event_habit_id_fkey"
        FOREIGN KEY ("habit_id") REFERENCES "habit" ("id")
        ON DELETE RESTRICT ON UPDATE CASCADE,
    CONSTRAINT "progress_event_note_id_fkey"
        FOREIGN KEY ("note_id") REFERENCES "occurrence_note" ("id")
        ON DELETE RESTRICT ON UPDATE CASCADE,
    CONSTRAINT "progress_event_supersedes_id_fkey"
        FOREIGN KEY ("supersedes_id") REFERENCES "progress_event" ("id")
        ON DELETE RESTRICT ON UPDATE CASCADE
);

CREATE TABLE "occurrence_resolution" (
    "id" TEXT NOT NULL PRIMARY KEY,
    "occurrence_id" TEXT NOT NULL UNIQUE,
    "resolution" TEXT NOT NULL CHECK (
        "resolution" IN (
            'unknown', 'partial', 'success', 'explicit_failure',
            'anti_habit_occurred', 'excused'
        )
    ),
    "resolved_scaled_integer" BIGINT,
    "resolved_scale" INTEGER,
    "successful_binary_units" INTEGER NOT NULL DEFAULT 0 CHECK ("successful_binary_units" >= 0),
    "distinct_progress_dates" INTEGER NOT NULL DEFAULT 0 CHECK (
        "distinct_progress_dates" BETWEEN 0 AND 7
    ),
    "success_flag" BOOLEAN NOT NULL,
    "calculated_revision" INTEGER NOT NULL CHECK ("calculated_revision" > 0),
    "calculated_at_utc" DATETIME NOT NULL,
    CHECK (
        ("resolved_scaled_integer" IS NULL AND "resolved_scale" IS NULL)
        OR ("resolved_scaled_integer" IS NOT NULL AND "resolved_scale" BETWEEN 0 AND 18)
    ),
    CONSTRAINT "occurrence_resolution_occurrence_id_fkey"
        FOREIGN KEY ("occurrence_id") REFERENCES "occurrence" ("id")
        ON DELETE CASCADE ON UPDATE CASCADE
);

CREATE TABLE "edit_audit" (
    "id" TEXT NOT NULL PRIMARY KEY,
    "entity_type" TEXT NOT NULL,
    "entity_id" TEXT NOT NULL,
    "actor_id" TEXT NOT NULL,
    "actor_kind" TEXT NOT NULL,
    "before_hash" TEXT,
    "after_hash" TEXT NOT NULL,
    "reason" TEXT NOT NULL CHECK (length(trim("reason")) > 0),
    "effective_local_date" DATETIME NOT NULL,
    "recorded_at_utc" DATETIME NOT NULL,
    "operation_id" TEXT NOT NULL UNIQUE,
    "originating_device_id" TEXT NOT NULL,
    "revision" INTEGER NOT NULL DEFAULT 1 CHECK ("revision" > 0),
    "sync_state" TEXT NOT NULL DEFAULT 'local',
    "tombstoned_at_utc" DATETIME
);

CREATE INDEX "workspace_owner_profile_id_idx"
    ON "workspace" ("owner_profile_id");
CREATE INDEX "category_workspace_active_order_idx"
    ON "category" ("workspace_id", "archived_at_utc", "display_order");
CREATE UNIQUE INDEX "category_active_name_key"
    ON "category" ("workspace_id", lower("name"))
    WHERE "archived_at_utc" IS NULL AND "tombstoned_at_utc" IS NULL;
CREATE INDEX "habit_workspace_active_category_order_idx"
    ON "habit" ("workspace_id", "archived_at_utc", "category_id", "display_order");
CREATE INDEX "habit_parent_habit_id_idx"
    ON "habit" ("parent_habit_id");
CREATE UNIQUE INDEX "schedule_revision_operation_id_key"
    ON "schedule_revision" ("operation_id");
CREATE UNIQUE INDEX "schedule_revision_habit_effective_from_key"
    ON "schedule_revision" ("habit_id", "effective_from_local_date");
CREATE INDEX "schedule_revision_habit_effective_range_idx"
    ON "schedule_revision" (
        "habit_id", "effective_from_local_date", "effective_to_local_date"
    );
CREATE INDEX "unit_definition_workspace_name_idx"
    ON "unit_definition" ("workspace_id", "name");
CREATE UNIQUE INDEX "target_revision_operation_id_key"
    ON "target_revision" ("operation_id");
CREATE UNIQUE INDEX "target_revision_habit_effective_from_key"
    ON "target_revision" ("habit_id", "effective_from_local_date");
CREATE INDEX "target_revision_habit_effective_range_idx"
    ON "target_revision" (
        "habit_id", "effective_from_local_date", "effective_to_local_date"
    );
CREATE UNIQUE INDEX "habit_revision_operation_id_key"
    ON "habit_revision" ("operation_id");
CREATE UNIQUE INDEX "habit_revision_habit_effective_from_key"
    ON "habit_revision" ("habit_id", "effective_from_date");
CREATE INDEX "occurrence_window_end_status_idx"
    ON "occurrence" ("window_end_utc", "status_cache");
CREATE INDEX "occurrence_effective_local_date_idx"
    ON "occurrence" ("effective_local_date");
CREATE UNIQUE INDEX "occurrence_habit_local_period_key"
    ON "occurrence" ("habit_id", "local_period_key");
CREATE INDEX "progress_event_occurrence_recorded_idx"
    ON "progress_event" ("occurrence_id", "recorded_at_utc");
CREATE INDEX "progress_event_habit_effective_date_idx"
    ON "progress_event" ("habit_id", "effective_local_date");
CREATE INDEX "edit_audit_entity_recorded_idx"
    ON "edit_audit" ("entity_type", "entity_id", "recorded_at_utc");

-- Parent and child must share a workspace; recursive checks reject cycles
-- and trees deeper than the three levels accepted by the pure domain model.
CREATE TRIGGER "habit_validate_parent_insert"
BEFORE INSERT ON "habit"
WHEN NEW."parent_habit_id" IS NOT NULL
BEGIN
    SELECT CASE WHEN NOT EXISTS (
        SELECT 1 FROM "habit" parent
        WHERE parent."id" = NEW."parent_habit_id"
          AND parent."workspace_id" = NEW."workspace_id"
    ) THEN RAISE(ABORT, 'habit parent must exist in the same workspace') END;

    WITH RECURSIVE ancestors("id", "parent_habit_id", "depth") AS (
        SELECT "id", "parent_habit_id", 1
        FROM "habit" WHERE "id" = NEW."parent_habit_id"
        UNION ALL
        SELECT parent."id", parent."parent_habit_id", ancestors."depth" + 1
        FROM "habit" parent
        JOIN ancestors ON parent."id" = ancestors."parent_habit_id"
        WHERE ancestors."depth" < 4
    )
    SELECT CASE WHEN COALESCE(MAX("depth"), 0) + 1 > 3
        THEN RAISE(ABORT, 'habit hierarchy exceeds three levels') END
    FROM ancestors;
END;

CREATE TRIGGER "habit_validate_parent_update"
BEFORE UPDATE OF "parent_habit_id", "workspace_id" ON "habit"
BEGIN
    SELECT CASE WHEN NEW."parent_habit_id" = NEW."id"
        THEN RAISE(ABORT, 'habit cannot parent itself') END;
    SELECT CASE WHEN NEW."parent_habit_id" IS NOT NULL AND NOT EXISTS (
        SELECT 1 FROM "habit" parent
        WHERE parent."id" = NEW."parent_habit_id"
          AND parent."workspace_id" = NEW."workspace_id"
    ) THEN RAISE(ABORT, 'habit parent must exist in the same workspace') END;
    SELECT CASE WHEN EXISTS (
        SELECT 1 FROM "habit" child
        WHERE child."parent_habit_id" = NEW."id"
          AND child."workspace_id" <> NEW."workspace_id"
    ) THEN RAISE(ABORT, 'habit children must remain in the same workspace') END;

    WITH RECURSIVE ancestors("id", "parent_habit_id", "depth") AS (
        SELECT "id", "parent_habit_id", 1
        FROM "habit" WHERE "id" = NEW."parent_habit_id"
        UNION ALL
        SELECT parent."id", parent."parent_habit_id", ancestors."depth" + 1
        FROM "habit" parent
        JOIN ancestors ON parent."id" = ancestors."parent_habit_id"
        WHERE ancestors."depth" < 100
    )
    SELECT CASE WHEN EXISTS (
        SELECT 1 FROM ancestors WHERE "id" = NEW."id"
    ) THEN RAISE(ABORT, 'habit hierarchy cycle detected') END;

    WITH RECURSIVE
    ancestors("id", "parent_habit_id", "depth") AS (
        SELECT "id", "parent_habit_id", 1
        FROM "habit" WHERE "id" = NEW."parent_habit_id"
        UNION ALL
        SELECT parent."id", parent."parent_habit_id", ancestors."depth" + 1
        FROM "habit" parent
        JOIN ancestors ON parent."id" = ancestors."parent_habit_id"
        WHERE ancestors."depth" < 4
    ),
    descendants("id", "depth") AS (
        SELECT NEW."id", 1
        UNION ALL
        SELECT child."id", descendants."depth" + 1
        FROM "habit" child
        JOIN descendants ON child."parent_habit_id" = descendants."id"
        WHERE descendants."depth" < 4
    )
    SELECT CASE WHEN
        COALESCE((SELECT MAX("depth") FROM ancestors), 0)
        + COALESCE((SELECT MAX("depth") FROM descendants), 1) > 3
        THEN RAISE(ABORT, 'habit hierarchy exceeds three levels') END;
END;

CREATE TRIGGER "habit_prevent_delete"
BEFORE DELETE ON "habit"
BEGIN
    SELECT RAISE(ABORT, 'habits are tombstoned, not deleted');
END;

CREATE TRIGGER "habit_block_tombstoned_mutation"
BEFORE UPDATE ON "habit"
WHEN OLD."tombstoned_at_utc" IS NOT NULL
 AND NEW."tombstoned_at_utc" IS NOT NULL
BEGIN
    SELECT RAISE(ABORT, 'tombstoned habit only accepts restoration');
END;

-- NULL ends are implicitly closed by the next effective-from value. Explicit
-- ends may not cross either an earlier or a later immutable revision.
CREATE TRIGGER "schedule_revision_validate_insert"
BEFORE INSERT ON "schedule_revision"
BEGIN
    SELECT CASE WHEN EXISTS (
        SELECT 1 FROM "habit"
        WHERE "id" = NEW."habit_id" AND "tombstoned_at_utc" IS NOT NULL
    ) THEN RAISE(ABORT, 'tombstoned habit rejects schedule revisions') END;
    SELECT CASE WHEN EXISTS (
        SELECT 1 FROM "schedule_revision" prior
        WHERE prior."habit_id" = NEW."habit_id"
          AND prior."effective_from_local_date" < NEW."effective_from_local_date"
          AND prior."effective_to_local_date" IS NOT NULL
          AND prior."effective_to_local_date" > NEW."effective_from_local_date"
    ) THEN RAISE(ABORT, 'schedule revision range overlaps prior revision') END;
    SELECT CASE WHEN NEW."effective_to_local_date" IS NOT NULL AND EXISTS (
        SELECT 1 FROM "schedule_revision" successor
        WHERE successor."habit_id" = NEW."habit_id"
          AND successor."effective_from_local_date" > NEW."effective_from_local_date"
          AND successor."effective_from_local_date" < NEW."effective_to_local_date"
    ) THEN RAISE(ABORT, 'schedule revision range overlaps successor revision') END;
END;

CREATE TRIGGER "target_revision_validate_insert"
BEFORE INSERT ON "target_revision"
BEGIN
    SELECT CASE WHEN EXISTS (
        SELECT 1 FROM "habit"
        WHERE "id" = NEW."habit_id" AND "tombstoned_at_utc" IS NOT NULL
    ) THEN RAISE(ABORT, 'tombstoned habit rejects target revisions') END;
    SELECT CASE WHEN (
        SELECT "tracking_mode" FROM "habit" WHERE "id" = NEW."habit_id"
    ) <> NEW."target_kind"
        THEN RAISE(ABORT, 'target kind must match habit tracking mode') END;
    SELECT CASE WHEN NEW."unit_id" IS NOT NULL AND NOT EXISTS (
        SELECT 1
        FROM "unit_definition" unit
        JOIN "habit" ON "habit"."id" = NEW."habit_id"
        WHERE unit."id" = NEW."unit_id"
          AND unit."decimal_scale" = NEW."target_scale"
          AND (unit."is_global" = 1 OR unit."workspace_id" = "habit"."workspace_id")
    ) THEN RAISE(ABORT, 'target scale or unit workspace is incompatible') END;
    SELECT CASE WHEN EXISTS (
        SELECT 1 FROM "target_revision" prior
        WHERE prior."habit_id" = NEW."habit_id"
          AND prior."effective_from_local_date" < NEW."effective_from_local_date"
          AND prior."effective_to_local_date" IS NOT NULL
          AND prior."effective_to_local_date" > NEW."effective_from_local_date"
    ) THEN RAISE(ABORT, 'target revision range overlaps prior revision') END;
    SELECT CASE WHEN NEW."effective_to_local_date" IS NOT NULL AND EXISTS (
        SELECT 1 FROM "target_revision" successor
        WHERE successor."habit_id" = NEW."habit_id"
          AND successor."effective_from_local_date" > NEW."effective_from_local_date"
          AND successor."effective_from_local_date" < NEW."effective_to_local_date"
    ) THEN RAISE(ABORT, 'target revision range overlaps successor revision') END;
END;

CREATE TRIGGER "habit_revision_validate_insert"
BEFORE INSERT ON "habit_revision"
BEGIN
    SELECT CASE WHEN EXISTS (
        SELECT 1 FROM "habit"
        WHERE "id" = NEW."habit_id" AND "tombstoned_at_utc" IS NOT NULL
    ) THEN RAISE(ABORT, 'tombstoned habit rejects habit revisions') END;
    SELECT CASE WHEN NOT EXISTS (
        SELECT 1
        FROM "schedule_revision" schedule
        JOIN "target_revision" target ON target."id" = NEW."target_revision_id"
        WHERE schedule."id" = NEW."schedule_revision_id"
          AND schedule."habit_id" = NEW."habit_id"
          AND target."habit_id" = NEW."habit_id"
    ) THEN RAISE(ABORT, 'habit revision references another habit') END;
END;

CREATE TRIGGER "occurrence_validate_insert"
BEFORE INSERT ON "occurrence"
BEGIN
    SELECT CASE WHEN EXISTS (
        SELECT 1 FROM "habit"
        WHERE "id" = NEW."habit_id" AND "tombstoned_at_utc" IS NOT NULL
    ) THEN RAISE(ABORT, 'tombstoned habit rejects occurrences') END;
    SELECT CASE WHEN NOT EXISTS (
        SELECT 1
        FROM "schedule_revision" schedule
        JOIN "target_revision" target ON target."id" = NEW."target_revision_id"
        WHERE schedule."id" = NEW."schedule_revision_id"
          AND schedule."habit_id" = NEW."habit_id"
          AND target."habit_id" = NEW."habit_id"
          AND target."target_kind" = NEW."required_kind"
          AND (
              NEW."required_kind" = 'binary'
              OR (
                  target."target_scale" = NEW."required_scale"
                  AND target."target_scaled_integer" = NEW."required_scaled_integer"
              )
          )
    ) THEN RAISE(ABORT, 'occurrence revisions or requirement are incompatible') END;
END;

CREATE TRIGGER "progress_event_validate_insert"
BEFORE INSERT ON "progress_event"
BEGIN
    SELECT CASE WHEN NOT EXISTS (
        SELECT 1
        FROM "occurrence"
        JOIN "habit" ON "habit"."id" = "occurrence"."habit_id"
        WHERE "occurrence"."id" = NEW."occurrence_id"
          AND "occurrence"."habit_id" = NEW."habit_id"
          AND "habit"."tombstoned_at_utc" IS NULL
    ) THEN RAISE(ABORT, 'event occurrence/habit is incompatible or tombstoned') END;
    SELECT CASE WHEN NEW."note_id" IS NOT NULL AND NOT EXISTS (
        SELECT 1 FROM "occurrence_note"
        WHERE "id" = NEW."note_id"
          AND "occurrence_id" = NEW."occurrence_id"
    ) THEN RAISE(ABORT, 'event note belongs to another occurrence') END;
    SELECT CASE WHEN NEW."amount_scale" IS NOT NULL AND (
        SELECT "required_scale" FROM "occurrence" WHERE "id" = NEW."occurrence_id"
    ) <> NEW."amount_scale"
        THEN RAISE(ABORT, 'event scale does not match occurrence') END;
END;

-- Canonical revision/event/audit rows are append-only. Derived occurrence
-- resolutions remain replaceable because they are rebuilt after each event.
CREATE TRIGGER "schedule_revision_prevent_update"
BEFORE UPDATE ON "schedule_revision"
BEGIN SELECT RAISE(ABORT, 'schedule revisions are append-only'); END;
CREATE TRIGGER "schedule_revision_prevent_delete"
BEFORE DELETE ON "schedule_revision"
BEGIN SELECT RAISE(ABORT, 'schedule revisions are append-only'); END;
CREATE TRIGGER "target_revision_prevent_update"
BEFORE UPDATE ON "target_revision"
BEGIN SELECT RAISE(ABORT, 'target revisions are append-only'); END;
CREATE TRIGGER "target_revision_prevent_delete"
BEFORE DELETE ON "target_revision"
BEGIN SELECT RAISE(ABORT, 'target revisions are append-only'); END;
CREATE TRIGGER "habit_revision_prevent_update"
BEFORE UPDATE ON "habit_revision"
BEGIN SELECT RAISE(ABORT, 'habit revisions are append-only'); END;
CREATE TRIGGER "habit_revision_prevent_delete"
BEFORE DELETE ON "habit_revision"
BEGIN SELECT RAISE(ABORT, 'habit revisions are append-only'); END;
CREATE TRIGGER "progress_event_prevent_update"
BEFORE UPDATE ON "progress_event"
BEGIN SELECT RAISE(ABORT, 'progress events are append-only'); END;
CREATE TRIGGER "progress_event_prevent_delete"
BEFORE DELETE ON "progress_event"
BEGIN SELECT RAISE(ABORT, 'progress events are append-only'); END;
CREATE TRIGGER "edit_audit_prevent_update"
BEFORE UPDATE ON "edit_audit"
BEGIN SELECT RAISE(ABORT, 'edit audit records are append-only'); END;
CREATE TRIGGER "edit_audit_prevent_delete"
BEFORE DELETE ON "edit_audit"
BEGIN SELECT RAISE(ABORT, 'edit audit records are append-only'); END;

INSERT INTO "schema_metadata" ("version") VALUES (202607300002);
