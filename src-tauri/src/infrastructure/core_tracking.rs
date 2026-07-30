use chrono::Utc;
use forge_application::{
    CoreRuntimePort, CoreTrackingError, CoreTrackingFuture, CoreTrackingPort, EventCommit,
    HabitGenerationAggregate, LocalContext, LocalContextSeed, PersistedOccurrence,
    PreparedHabitAggregate, ProgressProjectionWrite,
};
use forge_domain::{
    audit::{ActorKind, AuditActor, AuditedEntity, ChangeSource, EditAudit},
    habit::{DestructiveDeleteConfirmation, Habit, HabitKind, NewHabit, ParentNode, TrackingMode},
    identity::{DeviceId, HabitId, OccurrenceId, UnitDefinitionId, WorkspaceId},
    measurement::{DecimalScale, ScaledValue},
    progress::{
        NewOccurrence, Occurrence, ProgressEvent, ProgressEventKind, RequiredAmount,
        ResolutionState,
    },
    revision::{
        EffectiveRevisionHistory, TargetDefinition, TargetRevision, UnitDefinition, UnitDimension,
        UnitScope,
    },
    schedule::{MonthDay, Schedule, ScheduleRevision, WeekdaySet, WeeklyQuota},
    temporal::{
        DateInterval, EffectiveDate, EffectiveDateRange, LocalPeriodKey, TimeZoneId, UtcInstant,
        UtcWindow, Weekday,
    },
};
use sqlx::{FromRow, Sqlite, SqlitePool, Transaction};
use std::{collections::BTreeMap, str::FromStr};
use uuid::Uuid;

#[derive(Clone)]
pub struct SystemCoreRuntime;

impl CoreRuntimePort for SystemCoreRuntime {
    fn now(&self) -> UtcInstant {
        UtcInstant::from_datetime(Utc::now())
    }

    fn local_date(&self, instant: UtcInstant, timezone: &TimeZoneId) -> EffectiveDate {
        EffectiveDate::from_date(
            instant
                .as_datetime()
                .with_timezone(&timezone.as_tz())
                .date_naive(),
        )
    }

    fn next_uuid_v7(&self) -> String {
        Uuid::now_v7().to_string()
    }
}

#[derive(Clone)]
pub struct SqlxCoreTrackingRepository {
    pool: SqlitePool,
}

impl SqlxCoreTrackingRepository {
    pub(crate) fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    async fn commit_progress_transaction(
        &self,
        write: ProgressProjectionWrite,
    ) -> Result<EventCommit, CoreTrackingError> {
        let mut transaction = self.pool.begin().await.map_err(database_error)?;
        let operation_id = write.operation_id.to_string();
        if let Some(existing) = sqlx::query_as::<_, ExistingOperationRow>(
            r#"
            SELECT occurrence_id, event_kind, amount_scaled_integer, amount_scale
            FROM progress_event
            WHERE operation_id = ?
            "#,
        )
        .bind(&operation_id)
        .fetch_optional(&mut *transaction)
        .await
        .map_err(database_error)?
        {
            ensure_duplicate_matches(&existing, &write)?;
            transaction.commit().await.map_err(database_error)?;
            return Ok(EventCommit { duplicate: true });
        }

        insert_progress_event(&mut transaction, &write)
            .await
            .map_err(database_error)?;
        upsert_resolution(&mut transaction, &write)
            .await
            .map_err(database_error)?;
        update_occurrence_projection(&mut transaction, &write)
            .await
            .map_err(database_error)?;
        if let Some(audit) = &write.audit {
            insert_edit_audit(&mut transaction, audit)
                .await
                .map_err(database_error)?;
        }
        transaction.commit().await.map_err(database_error)?;
        Ok(EventCommit { duplicate: false })
    }
}

impl CoreTrackingPort for SqlxCoreTrackingRepository {
    fn ensure_local_context<'a>(
        &'a self,
        seed: &'a LocalContextSeed,
    ) -> CoreTrackingFuture<'a, LocalContext> {
        Box::pin(async move {
            let mut transaction = self.pool.begin().await.map_err(database_error)?;
            if let Some(context) = select_local_context(&mut transaction).await? {
                transaction.commit().await.map_err(database_error)?;
                return Ok(context);
            }

            let now = seed.created_at.to_string();
            let actor_id = seed.context.actor_id.to_string();
            let workspace_id = seed.context.workspace_id.to_string();
            let category_id = seed.context.category_id.to_string();
            let device_id = seed.context.device_id.to_string();

            sqlx::query(
                r#"
                INSERT INTO user_profile (
                    id, display_name, locale, timezone, week_start,
                    created_at_utc, updated_at_utc, originating_device_id
                ) VALUES (?, 'Local User', 'en', ?, ?, ?, ?, ?)
                "#,
            )
            .bind(&actor_id)
            .bind(seed.timezone.as_str())
            .bind(weekday_to_i64(seed.week_start))
            .bind(&now)
            .bind(&now)
            .bind(&device_id)
            .execute(&mut *transaction)
            .await
            .map_err(database_error)?;

            sqlx::query(
                r#"
                INSERT INTO workspace (
                    id, owner_profile_id, name, created_at_utc, updated_at_utc,
                    originating_device_id
                ) VALUES (?, ?, 'Personal', ?, ?, ?)
                "#,
            )
            .bind(&workspace_id)
            .bind(&actor_id)
            .bind(&now)
            .bind(&now)
            .bind(&device_id)
            .execute(&mut *transaction)
            .await
            .map_err(database_error)?;

            sqlx::query(
                r#"
                INSERT INTO category (
                    id, workspace_id, name, icon, color_token, description,
                    display_order, created_at_utc, updated_at_utc,
                    originating_device_id
                ) VALUES (?, ?, 'General', 'circle', 'accent', '', 0, ?, ?, ?)
                "#,
            )
            .bind(&category_id)
            .bind(&workspace_id)
            .bind(&now)
            .bind(&now)
            .bind(&device_id)
            .execute(&mut *transaction)
            .await
            .map_err(database_error)?;

            transaction.commit().await.map_err(database_error)?;
            Ok(seed.context)
        })
    }

    fn load_parent_nodes(
        &self,
        workspace_id: WorkspaceId,
    ) -> CoreTrackingFuture<'_, Vec<ParentNode>> {
        Box::pin(async move {
            let rows = sqlx::query_as::<_, ParentRow>(
                r#"
                SELECT id, workspace_id, parent_habit_id
                FROM habit
                WHERE workspace_id = ? AND tombstoned_at_utc IS NULL
                "#,
            )
            .bind(workspace_id.to_string())
            .fetch_all(&self.pool)
            .await
            .map_err(database_error)?;

            rows.into_iter().map(parent_from_row).collect()
        })
    }

    fn create_habit(&self, aggregate: PreparedHabitAggregate) -> CoreTrackingFuture<'_, HabitId> {
        Box::pin(async move {
            let mut transaction = self.pool.begin().await.map_err(database_error)?;
            insert_habit(&mut transaction, &aggregate)
                .await
                .map_err(database_error)?;
            if let Some(unit) = &aggregate.unit {
                insert_unit(&mut transaction, unit, &aggregate)
                    .await
                    .map_err(database_error)?;
            }
            insert_schedule_revision(&mut transaction, &aggregate)
                .await
                .map_err(database_error)?;
            insert_target_revision(&mut transaction, &aggregate)
                .await
                .map_err(database_error)?;
            insert_habit_revision(&mut transaction, &aggregate)
                .await
                .map_err(database_error)?;
            transaction.commit().await.map_err(database_error)?;
            Ok(aggregate.habit.id())
        })
    }

    fn load_generation_aggregates(
        &self,
        inspected_dates: DateInterval,
    ) -> CoreTrackingFuture<'_, Vec<HabitGenerationAggregate>> {
        Box::pin(async move { load_generation_aggregates(&self.pool, inspected_dates).await })
    }

    fn store_occurrences(
        &self,
        occurrences: Vec<Occurrence>,
        device_id: DeviceId,
    ) -> CoreTrackingFuture<'_, ()> {
        Box::pin(async move {
            let mut transaction = self.pool.begin().await.map_err(database_error)?;
            for occurrence in &occurrences {
                insert_occurrence(&mut transaction, occurrence, device_id)
                    .await
                    .map_err(database_error)?;
            }
            transaction.commit().await.map_err(database_error)?;
            Ok(())
        })
    }

    fn load_open_occurrences(
        &self,
        as_of: UtcInstant,
    ) -> CoreTrackingFuture<'_, Vec<PersistedOccurrence>> {
        Box::pin(async move {
            let rows = sqlx::query_as::<_, OccurrenceRow>(&format!(
                "{OCCURRENCE_SELECT}
                 WHERE occurrence.window_start_utc <= ?
                   AND occurrence.window_end_utc > ?
                   AND occurrence.tombstoned_at_utc IS NULL
                   AND habit.tombstoned_at_utc IS NULL
                 ORDER BY occurrence.window_end_utc, habit.display_order, habit.id"
            ))
            .bind(as_of.to_string())
            .bind(as_of.to_string())
            .fetch_all(&self.pool)
            .await
            .map_err(database_error)?;

            let mut records = Vec::with_capacity(rows.len());
            for row in rows {
                records.push(load_persisted_occurrence(&self.pool, row).await?);
            }
            Ok(records)
        })
    }

    fn load_occurrence(
        &self,
        occurrence_id: OccurrenceId,
    ) -> CoreTrackingFuture<'_, PersistedOccurrence> {
        Box::pin(async move {
            let row = sqlx::query_as::<_, OccurrenceRow>(&format!(
                "{OCCURRENCE_SELECT}
                 WHERE occurrence.id = ?
                   AND occurrence.tombstoned_at_utc IS NULL
                   AND habit.tombstoned_at_utc IS NULL"
            ))
            .bind(occurrence_id.to_string())
            .fetch_optional(&self.pool)
            .await
            .map_err(database_error)?
            .ok_or_else(|| CoreTrackingError::invalid("occurrence was not found"))?;
            load_persisted_occurrence(&self.pool, row).await
        })
    }

    fn commit_progress(
        &self,
        write: ProgressProjectionWrite,
    ) -> CoreTrackingFuture<'_, EventCommit> {
        Box::pin(async move { self.commit_progress_transaction(write).await })
    }
}

const OCCURRENCE_SELECT: &str = r#"
    SELECT
        occurrence.id,
        occurrence.habit_id,
        occurrence.schedule_revision_id,
        occurrence.target_revision_id,
        occurrence.window_start_utc,
        occurrence.window_end_utc,
        occurrence.effective_local_date,
        occurrence.local_period_key,
        occurrence.schedule_timezone,
        occurrence.required_kind,
        occurrence.required_scaled_integer,
        occurrence.required_scale,
        occurrence.required_binary_units,
        occurrence.minimum_distinct_dates,
        occurrence.generated_at_utc,
        occurrence.projection_revision,
        habit.name AS habit_name,
        habit.kind AS habit_kind,
        habit.tracking_mode,
        unit_definition.symbol AS unit_symbol,
        occurrence_resolution.id AS resolution_id
    FROM occurrence
    JOIN habit ON habit.id = occurrence.habit_id
    JOIN target_revision ON target_revision.id = occurrence.target_revision_id
    LEFT JOIN unit_definition ON unit_definition.id = target_revision.unit_id
    LEFT JOIN occurrence_resolution
        ON occurrence_resolution.occurrence_id = occurrence.id
"#;

#[derive(FromRow)]
struct ContextRow {
    actor_id: String,
    workspace_id: String,
    category_id: String,
    device_id: String,
}

#[derive(FromRow)]
struct ParentRow {
    id: String,
    workspace_id: String,
    parent_habit_id: Option<String>,
}

#[derive(FromRow)]
struct HabitRow {
    id: String,
    workspace_id: String,
    category_id: String,
    parent_habit_id: Option<String>,
    kind: String,
    tracking_mode: String,
    name: String,
    description: String,
    private_notes: String,
    icon: String,
    color: String,
    start_local_date: String,
    end_local_date: Option<String>,
    display_order: i64,
    archived_effective_date: Option<String>,
    archived_at_utc: Option<String>,
    tombstoned_effective_date: Option<String>,
    tombstoned_at_utc: Option<String>,
    created_at_utc: String,
}

#[derive(FromRow)]
struct ScheduleRow {
    id: String,
    habit_id: String,
    kind: String,
    weekdays_mask: Option<i64>,
    week_start: i64,
    month_day: Option<i64>,
    weekly_quota: Option<i64>,
    timezone: String,
    effective_from_local_date: String,
    effective_to_local_date: Option<String>,
    recorded_at_utc: String,
}

#[derive(Clone, FromRow)]
struct TargetRow {
    id: String,
    habit_id: String,
    target_kind: String,
    target_scaled_integer: Option<i64>,
    target_scale: Option<i64>,
    unit_id: Option<String>,
    aggregation_mode: String,
    effective_from_local_date: String,
    effective_to_local_date: Option<String>,
    recorded_at_utc: String,
    unit_workspace_id: Option<String>,
    unit_name: Option<String>,
    unit_symbol: Option<String>,
    unit_decimal_scale: Option<i64>,
    unit_dimension: Option<String>,
    unit_is_global: Option<bool>,
}

#[derive(FromRow)]
struct OccurrenceRow {
    id: String,
    habit_id: String,
    schedule_revision_id: String,
    target_revision_id: String,
    window_start_utc: String,
    window_end_utc: String,
    effective_local_date: String,
    local_period_key: String,
    schedule_timezone: String,
    required_kind: String,
    required_scaled_integer: Option<i64>,
    required_scale: Option<i64>,
    required_binary_units: Option<i64>,
    minimum_distinct_dates: Option<i64>,
    generated_at_utc: String,
    projection_revision: i64,
    habit_name: String,
    habit_kind: String,
    tracking_mode: String,
    unit_symbol: Option<String>,
    resolution_id: Option<String>,
}

#[derive(FromRow)]
struct ProgressRow {
    id: String,
    occurrence_id: String,
    habit_id: String,
    event_kind: String,
    amount_scaled_integer: Option<i64>,
    amount_scale: Option<i64>,
    effective_local_date: String,
    recorded_at_utc: String,
    actor_id: String,
    actor_kind: String,
    device_id: String,
    source: String,
    note_id: Option<String>,
    supersedes_id: Option<String>,
    sync_operation_id: Option<String>,
}

#[derive(FromRow)]
struct ExistingOperationRow {
    occurrence_id: String,
    event_kind: String,
    amount_scaled_integer: Option<i64>,
    amount_scale: Option<i64>,
}

async fn select_local_context(
    transaction: &mut Transaction<'_, Sqlite>,
) -> Result<Option<LocalContext>, CoreTrackingError> {
    let row = sqlx::query_as::<_, ContextRow>(
        r#"
        SELECT
            user_profile.id AS actor_id,
            workspace.id AS workspace_id,
            category.id AS category_id,
            user_profile.originating_device_id AS device_id
        FROM user_profile
        JOIN workspace ON workspace.owner_profile_id = user_profile.id
        JOIN category ON category.workspace_id = workspace.id
        WHERE user_profile.tombstoned_at_utc IS NULL
          AND workspace.tombstoned_at_utc IS NULL
          AND category.tombstoned_at_utc IS NULL
          AND category.archived_at_utc IS NULL
        ORDER BY user_profile.created_at_utc, workspace.created_at_utc, category.display_order
        LIMIT 1
        "#,
    )
    .fetch_optional(&mut **transaction)
    .await
    .map_err(database_error)?;

    row.map(|row| {
        Ok(LocalContext {
            actor_id: parse_id(&row.actor_id)?,
            workspace_id: parse_id(&row.workspace_id)?,
            category_id: parse_id(&row.category_id)?,
            device_id: parse_id(&row.device_id)?,
        })
    })
    .transpose()
}

fn parent_from_row(row: ParentRow) -> Result<ParentNode, CoreTrackingError> {
    Ok(ParentNode {
        habit_id: parse_id(&row.id)?,
        workspace_id: parse_id(&row.workspace_id)?,
        parent_id: row.parent_habit_id.as_deref().map(parse_id).transpose()?,
    })
}

async fn insert_habit(
    transaction: &mut Transaction<'_, Sqlite>,
    aggregate: &PreparedHabitAggregate,
) -> Result<(), sqlx::Error> {
    let habit = &aggregate.habit;
    sqlx::query(
        r#"
        INSERT INTO habit (
            id, workspace_id, category_id, parent_habit_id, kind, tracking_mode,
            name, description, private_notes, icon, color, start_local_date,
            end_local_date, display_order, created_at_utc, updated_at_utc,
            originating_device_id
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(habit.id().to_string())
    .bind(habit.workspace_id().to_string())
    .bind(habit.category_id().to_string())
    .bind(habit.parent_id().map(|id| id.to_string()))
    .bind(habit_kind_to_str(habit.kind()))
    .bind(tracking_mode_to_str(habit.tracking_mode()))
    .bind(habit.name())
    .bind(habit.description())
    .bind(habit.private_notes())
    .bind(habit.icon())
    .bind(habit.color())
    .bind(habit.start_date().to_string())
    .bind(habit.end_date().map(|date| date.to_string()))
    .bind(habit.display_order())
    .bind(habit.created_at().to_string())
    .bind(habit.created_at().to_string())
    .bind(aggregate.device_id.to_string())
    .execute(&mut **transaction)
    .await?;
    Ok(())
}

async fn insert_unit(
    transaction: &mut Transaction<'_, Sqlite>,
    unit: &UnitDefinition,
    aggregate: &PreparedHabitAggregate,
) -> Result<(), sqlx::Error> {
    let (workspace_id, is_global) = match unit.scope {
        UnitScope::Global => (None, true),
        UnitScope::Workspace(id) => (Some(id.to_string()), false),
    };
    sqlx::query(
        r#"
        INSERT INTO unit_definition (
            id, workspace_id, name, symbol, decimal_scale, dimension, is_global,
            created_at_utc, updated_at_utc, originating_device_id
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(unit.id.to_string())
    .bind(workspace_id)
    .bind(unit.name.as_ref())
    .bind(unit.symbol.as_ref())
    .bind(i64::from(unit.decimal_scale.value()))
    .bind(unit_dimension_to_str(&unit.dimension))
    .bind(is_global)
    .bind(aggregate.habit.created_at().to_string())
    .bind(aggregate.habit.created_at().to_string())
    .bind(aggregate.device_id.to_string())
    .execute(&mut **transaction)
    .await?;
    Ok(())
}

async fn insert_schedule_revision(
    transaction: &mut Transaction<'_, Sqlite>,
    aggregate: &PreparedHabitAggregate,
) -> Result<(), sqlx::Error> {
    let revision = &aggregate.schedule_revision;
    let (kind, weekdays_mask, month_day, weekly_quota) = schedule_columns(revision.schedule());
    sqlx::query(
        r#"
        INSERT INTO schedule_revision (
            id, habit_id, kind, interval_count, weekdays_mask, week_start,
            month_day, weekly_quota, timezone, effective_from_local_date,
            effective_to_local_date, recorded_at_utc, actor_id, actor_kind,
            source, operation_id, originating_device_id
        ) VALUES (?, ?, ?, 1, ?, ?, ?, ?, ?, ?, ?, ?, ?, 'user',
                  'today_dashboard', ?, ?)
        "#,
    )
    .bind(revision.id().to_string())
    .bind(revision.habit_id().to_string())
    .bind(kind)
    .bind(weekdays_mask)
    .bind(weekday_to_i64(revision.week_start()))
    .bind(month_day)
    .bind(weekly_quota)
    .bind(revision.timezone().as_str())
    .bind(revision.effective_range().starts_on().to_string())
    .bind(
        revision
            .effective_range()
            .ends_before()
            .map(|date| date.to_string()),
    )
    .bind(revision.recorded_at().to_string())
    .bind(aggregate.habit_revision.actor.actor_id.to_string())
    .bind(&aggregate.schedule_operation_id)
    .bind(aggregate.device_id.to_string())
    .execute(&mut **transaction)
    .await?;
    Ok(())
}

async fn insert_target_revision(
    transaction: &mut Transaction<'_, Sqlite>,
    aggregate: &PreparedHabitAggregate,
) -> Result<(), sqlx::Error> {
    let revision = &aggregate.target_revision;
    let (kind, units, scale, unit_id) = match revision.definition() {
        TargetDefinition::Binary => ("binary", None, None, None),
        TargetDefinition::Measurable { target, unit_id } => (
            "measurable",
            Some(target.scaled_units()),
            Some(i64::from(target.scale().value())),
            Some(unit_id.to_string()),
        ),
    };
    sqlx::query(
        r#"
        INSERT INTO target_revision (
            id, habit_id, target_kind, target_scaled_integer, target_scale,
            unit_id, aggregation_mode, effective_from_local_date,
            effective_to_local_date, recorded_at_utc, actor_id, actor_kind,
            source, operation_id, originating_device_id
        ) VALUES (?, ?, ?, ?, ?, ?, 'per_occurrence', ?, ?, ?, ?, 'user',
                  'today_dashboard', ?, ?)
        "#,
    )
    .bind(revision.id().to_string())
    .bind(revision.habit_id().to_string())
    .bind(kind)
    .bind(units)
    .bind(scale)
    .bind(unit_id)
    .bind(revision.effective_range().starts_on().to_string())
    .bind(
        revision
            .effective_range()
            .ends_before()
            .map(|date| date.to_string()),
    )
    .bind(revision.recorded_at().to_string())
    .bind(aggregate.habit_revision.actor.actor_id.to_string())
    .bind(&aggregate.target_operation_id)
    .bind(aggregate.device_id.to_string())
    .execute(&mut **transaction)
    .await?;
    Ok(())
}

async fn insert_habit_revision(
    transaction: &mut Transaction<'_, Sqlite>,
    aggregate: &PreparedHabitAggregate,
) -> Result<(), sqlx::Error> {
    let revision = &aggregate.habit_revision;
    sqlx::query(
        r#"
        INSERT INTO habit_revision (
            id, habit_id, effective_from_date, recorded_at_utc,
            schedule_revision_id, target_revision_id, changed_fields_json,
            actor_id, actor_kind, source, operation_id, originating_device_id
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, 'user', 'today_dashboard', ?, ?)
        "#,
    )
    .bind(revision.id.to_string())
    .bind(revision.habit_id.to_string())
    .bind(revision.effective_from.to_string())
    .bind(revision.recorded_at.to_string())
    .bind(revision.schedule_revision_id.to_string())
    .bind(revision.target_revision_id.to_string())
    .bind(
        r#"["kind","tracking_mode","name","description","private_notes","icon","color","category","parent","schedule","target","start_date","end_date","display_order"]"#,
    )
    .bind(revision.actor.actor_id.to_string())
    .bind(&aggregate.habit_operation_id)
    .bind(aggregate.device_id.to_string())
    .execute(&mut **transaction)
    .await?;
    Ok(())
}

async fn load_generation_aggregates(
    pool: &SqlitePool,
    inspected_dates: DateInterval,
) -> Result<Vec<HabitGenerationAggregate>, CoreTrackingError> {
    let habit_rows = sqlx::query_as::<_, HabitRow>(
        r#"
        SELECT
            id, workspace_id, category_id, parent_habit_id, kind, tracking_mode,
            name, description, private_notes, icon, color, start_local_date,
            end_local_date, display_order, archived_effective_date,
            archived_at_utc, tombstoned_effective_date, tombstoned_at_utc,
            created_at_utc
        FROM habit
        WHERE tombstoned_at_utc IS NULL
          AND start_local_date < ?
          AND (end_local_date IS NULL OR end_local_date >= ?)
        ORDER BY id
        "#,
    )
    .bind(inspected_dates.ends_before().to_string())
    .bind(inspected_dates.starts_on().to_string())
    .fetch_all(pool)
    .await
    .map_err(database_error)?;

    let schedule_rows = sqlx::query_as::<_, ScheduleRow>(
        r#"
        SELECT
            id, habit_id, kind, weekdays_mask, week_start, month_day,
            weekly_quota, timezone, effective_from_local_date,
            effective_to_local_date, recorded_at_utc
        FROM schedule_revision
        WHERE tombstoned_at_utc IS NULL
        ORDER BY habit_id, effective_from_local_date
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(database_error)?;
    let target_rows = sqlx::query_as::<_, TargetRow>(
        r#"
        SELECT
            target_revision.id, target_revision.habit_id,
            target_revision.target_kind, target_revision.target_scaled_integer,
            target_revision.target_scale, target_revision.unit_id,
            target_revision.aggregation_mode,
            target_revision.effective_from_local_date,
            target_revision.effective_to_local_date,
            target_revision.recorded_at_utc,
            unit_definition.workspace_id AS unit_workspace_id,
            unit_definition.name AS unit_name,
            unit_definition.symbol AS unit_symbol,
            unit_definition.decimal_scale AS unit_decimal_scale,
            unit_definition.dimension AS unit_dimension,
            unit_definition.is_global AS unit_is_global
        FROM target_revision
        LEFT JOIN unit_definition ON unit_definition.id = target_revision.unit_id
        WHERE target_revision.tombstoned_at_utc IS NULL
        ORDER BY target_revision.habit_id, target_revision.effective_from_local_date
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(database_error)?;

    let mut schedules_by_habit: BTreeMap<String, Vec<ScheduleRow>> = BTreeMap::new();
    for row in schedule_rows {
        schedules_by_habit
            .entry(row.habit_id.clone())
            .or_default()
            .push(row);
    }
    let mut targets_by_habit: BTreeMap<String, Vec<TargetRow>> = BTreeMap::new();
    for row in target_rows {
        targets_by_habit
            .entry(row.habit_id.clone())
            .or_default()
            .push(row);
    }

    let mut aggregates = Vec::with_capacity(habit_rows.len());
    for row in habit_rows {
        let habit_key = row.id.clone();
        let habit = habit_from_row(row)?;
        let schedule_rows = schedules_by_habit
            .remove(&habit_key)
            .ok_or_else(|| CoreTrackingError::unavailable("habit has no schedule revision"))?;
        let target_rows = targets_by_habit
            .remove(&habit_key)
            .ok_or_else(|| CoreTrackingError::unavailable("habit has no target revision"))?;
        let schedules = schedule_history_from_rows(schedule_rows)?;
        let targets = target_history_from_rows(target_rows)?;
        aggregates.push(HabitGenerationAggregate {
            habit,
            schedules,
            targets,
        });
    }
    Ok(aggregates)
}

fn habit_from_row(row: HabitRow) -> Result<Habit, CoreTrackingError> {
    let mut habit = Habit::new(NewHabit {
        id: parse_id(&row.id)?,
        workspace_id: parse_id(&row.workspace_id)?,
        category_id: parse_id(&row.category_id)?,
        parent_id: row.parent_habit_id.as_deref().map(parse_id).transpose()?,
        kind: habit_kind_from_str(&row.kind)?,
        tracking_mode: tracking_mode_from_str(&row.tracking_mode)?,
        name: row.name.into_boxed_str(),
        description: row.description.into_boxed_str(),
        private_notes: row.private_notes.into_boxed_str(),
        icon: row.icon.into_boxed_str(),
        color: row.color.into_boxed_str(),
        start_date: parse_date(&row.start_local_date)?,
        end_date: row.end_local_date.as_deref().map(parse_date).transpose()?,
        display_order: row.display_order,
        created_at: parse_instant(&row.created_at_utc)?,
    })
    .map_err(|error| CoreTrackingError::unavailable(error.to_string()))?;

    if let (Some(effective), Some(recorded)) = (
        row.archived_effective_date.as_deref(),
        row.archived_at_utc.as_deref(),
    ) {
        habit
            .archive(parse_date(effective)?, parse_instant(recorded)?)
            .map_err(|error| CoreTrackingError::unavailable(error.to_string()))?;
    }
    if let (Some(effective), Some(recorded)) = (
        row.tombstoned_effective_date.as_deref(),
        row.tombstoned_at_utc.as_deref(),
    ) {
        habit
            .tombstone(
                parse_date(effective)?,
                parse_instant(recorded)?,
                DestructiveDeleteConfirmation::confirmed(),
            )
            .map_err(|error| CoreTrackingError::unavailable(error.to_string()))?;
    }
    Ok(habit)
}

fn schedule_history_from_rows(
    rows: Vec<ScheduleRow>,
) -> Result<EffectiveRevisionHistory<ScheduleRevision>, CoreTrackingError> {
    let starts = rows
        .iter()
        .map(|row| parse_date(&row.effective_from_local_date))
        .collect::<Result<Vec<_>, _>>()?;
    let mut revisions = Vec::with_capacity(rows.len());
    for (index, row) in rows.into_iter().enumerate() {
        let explicit_end = row
            .effective_to_local_date
            .as_deref()
            .map(parse_date)
            .transpose()?;
        let implicit_end = starts.get(index + 1).copied();
        let end = minimum_optional_date(explicit_end, implicit_end);
        revisions.push(ScheduleRevision::new(
            parse_id(&row.id)?,
            parse_id(&row.habit_id)?,
            schedule_from_row(&row)?,
            TimeZoneId::parse(&row.timezone)
                .map_err(|error| CoreTrackingError::unavailable(error.to_string()))?,
            weekday_from_i64(row.week_start)?,
            EffectiveDateRange::new(starts[index], end)
                .map_err(|error| CoreTrackingError::unavailable(error.to_string()))?,
            parse_instant(&row.recorded_at_utc)?,
        ));
    }
    EffectiveRevisionHistory::try_new(revisions)
        .map_err(|error| CoreTrackingError::unavailable(error.to_string()))
}

fn target_history_from_rows(
    rows: Vec<TargetRow>,
) -> Result<EffectiveRevisionHistory<TargetRevision>, CoreTrackingError> {
    let starts = rows
        .iter()
        .map(|row| parse_date(&row.effective_from_local_date))
        .collect::<Result<Vec<_>, _>>()?;
    let mut revisions = Vec::with_capacity(rows.len());
    for (index, row) in rows.into_iter().enumerate() {
        if row.aggregation_mode != "per_occurrence" {
            return Err(CoreTrackingError::unavailable(
                "unsupported target aggregation mode in database",
            ));
        }
        let explicit_end = row
            .effective_to_local_date
            .as_deref()
            .map(parse_date)
            .transpose()?;
        let implicit_end = starts.get(index + 1).copied();
        let end = minimum_optional_date(explicit_end, implicit_end);
        let (definition, unit) = target_definition_and_unit(&row)?;
        revisions.push(
            TargetRevision::new(
                parse_id(&row.id)?,
                parse_id(&row.habit_id)?,
                definition,
                unit.as_ref(),
                EffectiveDateRange::new(starts[index], end)
                    .map_err(|error| CoreTrackingError::unavailable(error.to_string()))?,
                parse_instant(&row.recorded_at_utc)?,
            )
            .map_err(|error| CoreTrackingError::unavailable(error.to_string()))?,
        );
    }
    EffectiveRevisionHistory::try_new(revisions)
        .map_err(|error| CoreTrackingError::unavailable(error.to_string()))
}

fn target_definition_and_unit(
    row: &TargetRow,
) -> Result<(TargetDefinition, Option<UnitDefinition>), CoreTrackingError> {
    match row.target_kind.as_str() {
        "binary" => Ok((TargetDefinition::Binary, None)),
        "measurable" => {
            let scale = decimal_scale(row.target_scale)?;
            let unit_id: UnitDefinitionId =
                parse_id(row.unit_id.as_deref().ok_or_else(|| {
                    CoreTrackingError::unavailable("measurable target has no unit")
                })?)?;
            let unit_scale = decimal_scale(row.unit_decimal_scale)?;
            let is_global = row
                .unit_is_global
                .ok_or_else(|| CoreTrackingError::unavailable("measurable unit is absent"))?;
            let scope = if is_global {
                UnitScope::Global
            } else {
                UnitScope::Workspace(parse_id(row.unit_workspace_id.as_deref().ok_or_else(
                    || CoreTrackingError::unavailable("workspace unit has no workspace"),
                )?)?)
            };
            let unit = UnitDefinition {
                id: unit_id,
                scope,
                name: row
                    .unit_name
                    .as_deref()
                    .ok_or_else(|| CoreTrackingError::unavailable("measurable unit has no name"))?
                    .into(),
                symbol: row
                    .unit_symbol
                    .as_deref()
                    .ok_or_else(|| CoreTrackingError::unavailable("measurable unit has no symbol"))?
                    .into(),
                decimal_scale: unit_scale,
                dimension: unit_dimension_from_str(row.unit_dimension.as_deref().ok_or_else(
                    || CoreTrackingError::unavailable("measurable unit has no dimension"),
                )?),
            };
            Ok((
                TargetDefinition::Measurable {
                    target: ScaledValue::from_scaled_units(
                        row.target_scaled_integer.ok_or_else(|| {
                            CoreTrackingError::unavailable("measurable target has no amount")
                        })?,
                        scale,
                    ),
                    unit_id,
                },
                Some(unit),
            ))
        }
        _ => Err(CoreTrackingError::unavailable(
            "unsupported target kind in database",
        )),
    }
}

async fn insert_occurrence(
    transaction: &mut Transaction<'_, Sqlite>,
    occurrence: &Occurrence,
    device_id: DeviceId,
) -> Result<(), sqlx::Error> {
    let (kind, scaled, scale, binary_units) = match occurrence.required_amount {
        RequiredAmount::BinaryUnits(units) => ("binary", None, None, Some(i64::from(units))),
        RequiredAmount::Measurable(value) => (
            "measurable",
            Some(value.scaled_units()),
            Some(i64::from(value.scale().value())),
            None,
        ),
    };
    sqlx::query(
        r#"
        INSERT INTO occurrence (
            id, habit_id, schedule_revision_id, target_revision_id,
            window_start_utc, window_end_utc, effective_local_date,
            local_period_key, schedule_timezone, required_kind,
            required_scaled_integer, required_scale, required_binary_units,
            minimum_distinct_dates, status_cache, generated_at_utc,
            projection_revision, originating_device_id
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 'unknown', ?, 0, ?)
        ON CONFLICT (habit_id, local_period_key) DO NOTHING
        "#,
    )
    .bind(occurrence.id.to_string())
    .bind(occurrence.habit_id.to_string())
    .bind(occurrence.schedule_revision_id.to_string())
    .bind(occurrence.target_revision_id.to_string())
    .bind(occurrence.window.starts_at().to_string())
    .bind(occurrence.window.ends_at().to_string())
    .bind(occurrence.effective_local_date.to_string())
    .bind(occurrence.local_period_key.to_string())
    .bind(occurrence.schedule_timezone.as_str())
    .bind(kind)
    .bind(scaled)
    .bind(scale)
    .bind(binary_units)
    .bind(occurrence.minimum_distinct_dates.map(i64::from))
    .bind(occurrence.generated_at.to_string())
    .bind(device_id.to_string())
    .execute(&mut **transaction)
    .await?;
    Ok(())
}

async fn load_persisted_occurrence(
    pool: &SqlitePool,
    row: OccurrenceRow,
) -> Result<PersistedOccurrence, CoreTrackingError> {
    let occurrence = occurrence_from_row(&row)?;
    let progress_rows = sqlx::query_as::<_, ProgressRow>(
        r#"
        SELECT
            id, occurrence_id, habit_id, event_kind, amount_scaled_integer,
            amount_scale, effective_local_date, recorded_at_utc, actor_id,
            actor_kind, device_id, source, note_id, supersedes_id,
            sync_operation_id
        FROM progress_event
        WHERE occurrence_id = ? AND tombstoned_at_utc IS NULL
        ORDER BY recorded_at_utc, id
        "#,
    )
    .bind(&row.id)
    .fetch_all(pool)
    .await
    .map_err(database_error)?;
    let events = progress_rows
        .into_iter()
        .map(progress_from_row)
        .collect::<Result<Vec<_>, _>>()?;

    Ok(PersistedOccurrence {
        habit_name: row.habit_name.into_boxed_str(),
        habit_kind: habit_kind_from_str(&row.habit_kind)?,
        tracking_mode: tracking_mode_from_str(&row.tracking_mode)?,
        occurrence,
        events,
        resolution_id: row.resolution_id.as_deref().map(parse_id).transpose()?,
        projection_revision: u64::try_from(row.projection_revision)
            .map_err(|_| CoreTrackingError::unavailable("invalid projection revision"))?,
        unit_symbol: row.unit_symbol.map(String::into_boxed_str),
    })
}

fn occurrence_from_row(row: &OccurrenceRow) -> Result<Occurrence, CoreTrackingError> {
    let required_amount = match row.required_kind.as_str() {
        "binary" => RequiredAmount::BinaryUnits(required_u8(
            row.required_binary_units,
            "required binary units",
        )?),
        "measurable" => RequiredAmount::Measurable(ScaledValue::from_scaled_units(
            row.required_scaled_integer.ok_or_else(|| {
                CoreTrackingError::unavailable("measurable occurrence has no amount")
            })?,
            decimal_scale(row.required_scale)?,
        )),
        _ => {
            return Err(CoreTrackingError::unavailable(
                "unsupported occurrence requirement kind",
            ))
        }
    };
    Occurrence::new(NewOccurrence {
        id: parse_id(&row.id)?,
        habit_id: parse_id(&row.habit_id)?,
        schedule_revision_id: parse_id(&row.schedule_revision_id)?,
        target_revision_id: parse_id(&row.target_revision_id)?,
        window: UtcWindow::new(
            parse_instant(&row.window_start_utc)?,
            parse_instant(&row.window_end_utc)?,
        )
        .map_err(|error| CoreTrackingError::unavailable(error.to_string()))?,
        effective_local_date: parse_date(&row.effective_local_date)?,
        local_period_key: parse_local_period_key(&row.local_period_key)?,
        schedule_timezone: TimeZoneId::parse(&row.schedule_timezone)
            .map_err(|error| CoreTrackingError::unavailable(error.to_string()))?,
        required_amount,
        minimum_distinct_dates: row
            .minimum_distinct_dates
            .map(|value| {
                u8::try_from(value).map_err(|_| {
                    CoreTrackingError::unavailable("invalid minimum distinct date count")
                })
            })
            .transpose()?,
        generated_at: parse_instant(&row.generated_at_utc)?,
    })
    .map_err(|error| CoreTrackingError::unavailable(error.to_string()))
}

fn progress_from_row(row: ProgressRow) -> Result<ProgressEvent, CoreTrackingError> {
    let kind =
        progress_kind_from_columns(&row.event_kind, row.amount_scaled_integer, row.amount_scale)?;
    Ok(ProgressEvent {
        id: parse_id(&row.id)?,
        occurrence_id: parse_id(&row.occurrence_id)?,
        habit_id: parse_id(&row.habit_id)?,
        kind,
        effective_date: parse_date(&row.effective_local_date)?,
        recorded_at: parse_instant(&row.recorded_at_utc)?,
        actor: AuditActor {
            actor_id: parse_id(&row.actor_id)?,
            kind: actor_kind_from_str(&row.actor_kind)?,
        },
        device_id: parse_id(&row.device_id)?,
        source: change_source_from_str(&row.source)?,
        note_id: row.note_id.as_deref().map(parse_id).transpose()?,
        supersedes_id: row.supersedes_id.as_deref().map(parse_id).transpose()?,
        sync_operation_id: row.sync_operation_id.as_deref().map(parse_id).transpose()?,
    })
}

async fn insert_progress_event(
    transaction: &mut Transaction<'_, Sqlite>,
    write: &ProgressProjectionWrite,
) -> Result<(), sqlx::Error> {
    let event = &write.event;
    let (kind, amount, scale) = progress_kind_columns(event.kind);
    sqlx::query(
        r#"
        INSERT INTO progress_event (
            id, occurrence_id, habit_id, event_kind, amount_scaled_integer,
            amount_scale, effective_local_date, recorded_at_utc, actor_id,
            actor_kind, device_id, source, note_id, supersedes_id,
            operation_id, sync_operation_id
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(event.id.to_string())
    .bind(event.occurrence_id.to_string())
    .bind(event.habit_id.to_string())
    .bind(kind)
    .bind(amount)
    .bind(scale)
    .bind(event.effective_date.to_string())
    .bind(event.recorded_at.to_string())
    .bind(event.actor.actor_id.to_string())
    .bind(actor_kind_to_str(event.actor.kind))
    .bind(event.device_id.to_string())
    .bind(change_source_to_str(event.source))
    .bind(event.note_id.map(|id| id.to_string()))
    .bind(event.supersedes_id.map(|id| id.to_string()))
    .bind(write.operation_id.to_string())
    .bind(event.sync_operation_id.map(|id| id.to_string()))
    .execute(&mut **transaction)
    .await?;
    Ok(())
}

async fn upsert_resolution(
    transaction: &mut Transaction<'_, Sqlite>,
    write: &ProgressProjectionWrite,
) -> Result<(), sqlx::Error> {
    let (total, scale) = write
        .reduction
        .resolved_total
        .map_or((None, None), |value| {
            (
                Some(value.scaled_units()),
                Some(i64::from(value.scale().value())),
            )
        });
    sqlx::query(
        r#"
        INSERT INTO occurrence_resolution (
            id, occurrence_id, resolution, resolved_scaled_integer,
            resolved_scale, successful_binary_units, distinct_progress_dates,
            success_flag, calculated_revision, calculated_at_utc
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        ON CONFLICT (occurrence_id) DO UPDATE SET
            resolution = excluded.resolution,
            resolved_scaled_integer = excluded.resolved_scaled_integer,
            resolved_scale = excluded.resolved_scale,
            successful_binary_units = excluded.successful_binary_units,
            distinct_progress_dates = excluded.distinct_progress_dates,
            success_flag = excluded.success_flag,
            calculated_revision = excluded.calculated_revision,
            calculated_at_utc = excluded.calculated_at_utc
        "#,
    )
    .bind(write.resolution_id.to_string())
    .bind(write.event.occurrence_id.to_string())
    .bind(resolution_state_to_str(write.reduction.state))
    .bind(total)
    .bind(scale)
    .bind(i64::from(write.reduction.successful_binary_units))
    .bind(i64::from(write.reduction.distinct_progress_dates))
    .bind(write.reduction.is_success())
    .bind(i64::try_from(write.calculated_revision).unwrap_or(i64::MAX))
    .bind(write.calculated_at.to_string())
    .execute(&mut **transaction)
    .await?;
    Ok(())
}

async fn update_occurrence_projection(
    transaction: &mut Transaction<'_, Sqlite>,
    write: &ProgressProjectionWrite,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        UPDATE occurrence
        SET status_cache = ?, projection_revision = ?, revision = revision + 1
        WHERE id = ?
        "#,
    )
    .bind(resolution_state_to_str(write.reduction.state))
    .bind(i64::try_from(write.calculated_revision).unwrap_or(i64::MAX))
    .bind(write.event.occurrence_id.to_string())
    .execute(&mut **transaction)
    .await?;
    Ok(())
}

async fn insert_edit_audit(
    transaction: &mut Transaction<'_, Sqlite>,
    audit: &EditAudit,
) -> Result<(), sqlx::Error> {
    let (entity_type, entity_id) = audited_entity_columns(audit.entity);
    sqlx::query(
        r#"
        INSERT INTO edit_audit (
            id, entity_type, entity_id, actor_id, actor_kind, before_hash,
            after_hash, reason, effective_local_date, recorded_at_utc,
            operation_id, originating_device_id
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(audit.id.to_string())
    .bind(entity_type)
    .bind(entity_id)
    .bind(audit.actor.actor_id.to_string())
    .bind(actor_kind_to_str(audit.actor.kind))
    .bind(audit.before_hash.as_deref())
    .bind(audit.after_hash.as_deref().unwrap_or(""))
    .bind(audit.reason.as_deref().unwrap_or("history edit"))
    .bind(audit.effective_date.to_string())
    .bind(audit.recorded_at.to_string())
    .bind(audit.id.to_string())
    .bind(audit.actor.actor_id.to_string())
    .execute(&mut **transaction)
    .await?;
    Ok(())
}

fn ensure_duplicate_matches(
    existing: &ExistingOperationRow,
    write: &ProgressProjectionWrite,
) -> Result<(), CoreTrackingError> {
    let (kind, amount, scale) = progress_kind_columns(write.event.kind);
    if existing.occurrence_id == write.event.occurrence_id.to_string()
        && existing.event_kind == kind
        && existing.amount_scaled_integer == amount
        && existing.amount_scale == scale
    {
        Ok(())
    } else {
        Err(CoreTrackingError::invalid(
            "operation identifier was already used for a different progress intent",
        ))
    }
}

fn parse_id<T>(value: &str) -> Result<T, CoreTrackingError>
where
    T: FromStr,
    T::Err: std::fmt::Display,
{
    value
        .parse()
        .map_err(|error: T::Err| CoreTrackingError::unavailable(error.to_string()))
}

fn parse_date(value: &str) -> Result<EffectiveDate, CoreTrackingError> {
    EffectiveDate::parse_iso(value)
        .map_err(|error| CoreTrackingError::unavailable(error.to_string()))
}

fn parse_instant(value: &str) -> Result<UtcInstant, CoreTrackingError> {
    UtcInstant::parse_rfc3339(value)
        .map_err(|error| CoreTrackingError::unavailable(error.to_string()))
}

fn decimal_scale(value: Option<i64>) -> Result<DecimalScale, CoreTrackingError> {
    let value = value.ok_or_else(|| CoreTrackingError::unavailable("decimal scale is absent"))?;
    let value = u8::try_from(value)
        .map_err(|_| CoreTrackingError::unavailable("decimal scale is outside u8"))?;
    DecimalScale::new(value).map_err(|error| CoreTrackingError::unavailable(error.to_string()))
}

fn required_u8(value: Option<i64>, field: &str) -> Result<u8, CoreTrackingError> {
    u8::try_from(value.ok_or_else(|| CoreTrackingError::unavailable(format!("{field} is absent")))?)
        .map_err(|_| CoreTrackingError::unavailable(format!("{field} is outside u8")))
}

fn minimum_optional_date(
    first: Option<EffectiveDate>,
    second: Option<EffectiveDate>,
) -> Option<EffectiveDate> {
    match (first, second) {
        (Some(first), Some(second)) => Some(first.min(second)),
        (Some(value), None) | (None, Some(value)) => Some(value),
        (None, None) => None,
    }
}

fn habit_kind_to_str(kind: HabitKind) -> &'static str {
    match kind {
        HabitKind::Habit => "habit",
        HabitKind::AntiHabit => "anti_habit",
    }
}

fn habit_kind_from_str(value: &str) -> Result<HabitKind, CoreTrackingError> {
    match value {
        "habit" => Ok(HabitKind::Habit),
        "anti_habit" => Ok(HabitKind::AntiHabit),
        _ => Err(CoreTrackingError::unavailable(
            "unsupported habit kind in database",
        )),
    }
}

fn tracking_mode_to_str(mode: TrackingMode) -> &'static str {
    match mode {
        TrackingMode::Binary => "binary",
        TrackingMode::Measurable => "measurable",
    }
}

fn tracking_mode_from_str(value: &str) -> Result<TrackingMode, CoreTrackingError> {
    match value {
        "binary" => Ok(TrackingMode::Binary),
        "measurable" => Ok(TrackingMode::Measurable),
        _ => Err(CoreTrackingError::unavailable(
            "unsupported tracking mode in database",
        )),
    }
}

fn schedule_columns(schedule: Schedule) -> (&'static str, Option<i64>, Option<i64>, Option<i64>) {
    match schedule {
        Schedule::Daily => ("daily", None, None, None),
        Schedule::Weekly => ("weekly", None, None, None),
        Schedule::Monthly { target_day } => {
            ("monthly", None, Some(i64::from(target_day.value())), None)
        }
        Schedule::TimesPerWeek { quota } => {
            ("times_per_week", None, None, Some(i64::from(quota.value())))
        }
        Schedule::SelectedWeekdays { weekdays } => (
            "selected_weekdays",
            Some(i64::from(weekdays.bitmask())),
            None,
            None,
        ),
    }
}

fn schedule_from_row(row: &ScheduleRow) -> Result<Schedule, CoreTrackingError> {
    match row.kind.as_str() {
        "daily" => Ok(Schedule::Daily),
        "weekly" => Ok(Schedule::Weekly),
        "monthly" => Ok(Schedule::Monthly {
            target_day: MonthDay::new(required_u8(row.month_day, "month day")?)
                .map_err(|error| CoreTrackingError::unavailable(error.to_string()))?,
        }),
        "times_per_week" => Ok(Schedule::TimesPerWeek {
            quota: WeeklyQuota::new(required_u8(row.weekly_quota, "weekly quota")?)
                .map_err(|error| CoreTrackingError::unavailable(error.to_string()))?,
        }),
        "selected_weekdays" => {
            let mask = required_u8(row.weekdays_mask, "weekday mask")?;
            let days = all_weekdays()
                .into_iter()
                .filter(|weekday| mask & (1 << weekday_to_i64(*weekday)) != 0);
            Ok(Schedule::SelectedWeekdays {
                weekdays: WeekdaySet::new(days)
                    .map_err(|error| CoreTrackingError::unavailable(error.to_string()))?,
            })
        }
        _ => Err(CoreTrackingError::unavailable(
            "unsupported schedule kind in database",
        )),
    }
}

fn all_weekdays() -> [Weekday; 7] {
    [
        Weekday::Monday,
        Weekday::Tuesday,
        Weekday::Wednesday,
        Weekday::Thursday,
        Weekday::Friday,
        Weekday::Saturday,
        Weekday::Sunday,
    ]
}

fn weekday_to_i64(day: Weekday) -> i64 {
    match day {
        Weekday::Monday => 0,
        Weekday::Tuesday => 1,
        Weekday::Wednesday => 2,
        Weekday::Thursday => 3,
        Weekday::Friday => 4,
        Weekday::Saturday => 5,
        Weekday::Sunday => 6,
    }
}

fn weekday_from_i64(value: i64) -> Result<Weekday, CoreTrackingError> {
    all_weekdays()
        .get(usize::try_from(value).unwrap_or(usize::MAX))
        .copied()
        .ok_or_else(|| CoreTrackingError::unavailable("invalid weekday in database"))
}

fn unit_dimension_to_str(dimension: &UnitDimension) -> String {
    match dimension {
        UnitDimension::Count => "count".to_owned(),
        UnitDimension::Distance => "distance".to_owned(),
        UnitDimension::Duration => "duration".to_owned(),
        UnitDimension::Volume => "volume".to_owned(),
        UnitDimension::Custom(value) => format!("custom:{value}"),
    }
}

fn unit_dimension_from_str(value: &str) -> UnitDimension {
    match value {
        "count" => UnitDimension::Count,
        "distance" => UnitDimension::Distance,
        "duration" => UnitDimension::Duration,
        "volume" => UnitDimension::Volume,
        _ => UnitDimension::Custom(
            value
                .strip_prefix("custom:")
                .unwrap_or(value)
                .to_owned()
                .into_boxed_str(),
        ),
    }
}

fn progress_kind_columns(kind: ProgressEventKind) -> (&'static str, Option<i64>, Option<i64>) {
    match kind {
        ProgressEventKind::BinaryCompleted => ("binary_completed", None, None),
        ProgressEventKind::BinaryIncomplete => ("binary_incomplete", None, None),
        ProgressEventKind::AntiHabitSuccess => ("anti_habit_success", None, None),
        ProgressEventKind::AntiHabitOccurred => ("anti_habit_occurred", None, None),
        ProgressEventKind::MeasurableAdded(value) => (
            "measurable_added",
            Some(value.scaled_units()),
            Some(i64::from(value.scale().value())),
        ),
        ProgressEventKind::MeasurableTotalCorrected(value) => (
            "measurable_total_corrected",
            Some(value.scaled_units()),
            Some(i64::from(value.scale().value())),
        ),
        ProgressEventKind::Excused => ("excused", None, None),
        ProgressEventKind::ExcusalRevoked => ("excusal_revoked", None, None),
        ProgressEventKind::Retracted => ("retracted", None, None),
    }
}

fn progress_kind_from_columns(
    kind: &str,
    amount: Option<i64>,
    scale: Option<i64>,
) -> Result<ProgressEventKind, CoreTrackingError> {
    let measurable = || {
        Ok(ScaledValue::from_scaled_units(
            amount.ok_or_else(|| CoreTrackingError::unavailable("progress amount is absent"))?,
            decimal_scale(scale)?,
        ))
    };
    match kind {
        "binary_completed" => Ok(ProgressEventKind::BinaryCompleted),
        "binary_incomplete" => Ok(ProgressEventKind::BinaryIncomplete),
        "anti_habit_success" => Ok(ProgressEventKind::AntiHabitSuccess),
        "anti_habit_occurred" => Ok(ProgressEventKind::AntiHabitOccurred),
        "measurable_added" => Ok(ProgressEventKind::MeasurableAdded(measurable()?)),
        "measurable_total_corrected" => {
            Ok(ProgressEventKind::MeasurableTotalCorrected(measurable()?))
        }
        "excused" => Ok(ProgressEventKind::Excused),
        "excusal_revoked" => Ok(ProgressEventKind::ExcusalRevoked),
        "retracted" => Ok(ProgressEventKind::Retracted),
        _ => Err(CoreTrackingError::unavailable(
            "unsupported progress event kind in database",
        )),
    }
}

fn actor_kind_to_str(kind: ActorKind) -> &'static str {
    match kind {
        ActorKind::User => "user",
        ActorKind::Manager => "manager",
        ActorKind::System => "system",
        ActorKind::Import => "import",
        ActorKind::Sync => "sync",
    }
}

fn actor_kind_from_str(value: &str) -> Result<ActorKind, CoreTrackingError> {
    match value {
        "user" => Ok(ActorKind::User),
        "manager" => Ok(ActorKind::Manager),
        "system" => Ok(ActorKind::System),
        "import" => Ok(ActorKind::Import),
        "sync" => Ok(ActorKind::Sync),
        _ => Err(CoreTrackingError::unavailable(
            "unsupported audit actor kind in database",
        )),
    }
}

fn change_source_to_str(source: ChangeSource) -> &'static str {
    match source {
        ChangeSource::TodayDashboard => "today_dashboard",
        ChangeSource::HabitDetail => "habit_detail",
        ChangeSource::QuickLog => "quick_log",
        ChangeSource::HistoryEditor => "history_editor",
        ChangeSource::Import => "import",
        ChangeSource::Sync => "sync",
        ChangeSource::System => "system",
    }
}

fn change_source_from_str(value: &str) -> Result<ChangeSource, CoreTrackingError> {
    match value {
        "today_dashboard" => Ok(ChangeSource::TodayDashboard),
        "habit_detail" => Ok(ChangeSource::HabitDetail),
        "quick_log" => Ok(ChangeSource::QuickLog),
        "history_editor" => Ok(ChangeSource::HistoryEditor),
        "import" => Ok(ChangeSource::Import),
        "sync" => Ok(ChangeSource::Sync),
        "system" => Ok(ChangeSource::System),
        _ => Err(CoreTrackingError::unavailable(
            "unsupported change source in database",
        )),
    }
}

fn resolution_state_to_str(state: ResolutionState) -> &'static str {
    match state {
        ResolutionState::Unknown => "unknown",
        ResolutionState::Success => "success",
        ResolutionState::ExplicitFailure => "explicit_failure",
        ResolutionState::AntiHabitOccurred => "anti_habit_occurred",
        ResolutionState::Partial => "partial",
        ResolutionState::Excused => "excused",
    }
}

fn audited_entity_columns(entity: AuditedEntity) -> (&'static str, String) {
    match entity {
        AuditedEntity::Workspace(id) => ("workspace", id.to_string()),
        AuditedEntity::Category(id) => ("category", id.to_string()),
        AuditedEntity::Habit(id) => ("habit", id.to_string()),
        AuditedEntity::ScheduleRevision(id) => ("schedule_revision", id.to_string()),
        AuditedEntity::TargetRevision(id) => ("target_revision", id.to_string()),
        AuditedEntity::UnitDefinition(id) => ("unit_definition", id.to_string()),
        AuditedEntity::Occurrence(id) => ("occurrence", id.to_string()),
        AuditedEntity::ProgressEvent(id) => ("progress_event", id.to_string()),
    }
}

fn parse_local_period_key(value: &str) -> Result<LocalPeriodKey, CoreTrackingError> {
    if let Some(date) = value.strip_prefix("day:") {
        return Ok(LocalPeriodKey::Day(parse_date(date)?));
    }
    if let Some(rest) = value.strip_prefix("week:") {
        let (date, weekday) = rest
            .rsplit_once(':')
            .ok_or_else(|| CoreTrackingError::unavailable("invalid weekly local period key"))?;
        return Ok(LocalPeriodKey::Week {
            starts_on: parse_date(date)?,
            week_start: weekday_from_name(weekday)?,
        });
    }
    if let Some(month) = value.strip_prefix("month:") {
        let (year, month) = month
            .split_once('-')
            .ok_or_else(|| CoreTrackingError::unavailable("invalid monthly local period key"))?;
        let year = year
            .parse::<i32>()
            .map_err(|_| CoreTrackingError::unavailable("invalid local period year"))?;
        let month = month
            .parse::<u8>()
            .map_err(|_| CoreTrackingError::unavailable("invalid local period month"))?;
        return LocalPeriodKey::month(year, month)
            .map_err(|error| CoreTrackingError::unavailable(error.to_string()));
    }
    Err(CoreTrackingError::unavailable(
        "unsupported local period key in database",
    ))
}

fn weekday_from_name(value: &str) -> Result<Weekday, CoreTrackingError> {
    match value {
        "Monday" => Ok(Weekday::Monday),
        "Tuesday" => Ok(Weekday::Tuesday),
        "Wednesday" => Ok(Weekday::Wednesday),
        "Thursday" => Ok(Weekday::Thursday),
        "Friday" => Ok(Weekday::Friday),
        "Saturday" => Ok(Weekday::Saturday),
        "Sunday" => Ok(Weekday::Sunday),
        _ => Err(CoreTrackingError::unavailable(
            "invalid weekday in local period key",
        )),
    }
}

fn database_error(error: sqlx::Error) -> CoreTrackingError {
    CoreTrackingError::unavailable(error.to_string())
}
