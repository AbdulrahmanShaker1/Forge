use forge_application::{
    CoreRuntimePort, CoreTrackingService, CreateHabitIntent, CreateTarget,
    MeasurableProgressIntent, ProgressIntent,
};
use forge_domain::{
    habit::{HabitKind, TrackingMode},
    identity::SyncOperationId,
    measurement::{DecimalScale, ScaledValue},
    revision::UnitDimension,
    schedule::Schedule,
    temporal::{EffectiveDate, TimeZoneId, UtcInstant, Weekday},
};
use forge_infrastructure::{SqliteDatabase, SystemCoreRuntime};
use sqlx::{Executor, SqlitePool};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Default)]
struct DeterministicRuntime {
    sequence: AtomicU64,
}

impl CoreRuntimePort for DeterministicRuntime {
    fn now(&self) -> UtcInstant {
        UtcInstant::parse_rfc3339("2026-07-30T10:00:00Z").unwrap()
    }

    fn local_date(&self, _instant: UtcInstant, _timezone: &TimeZoneId) -> EffectiveDate {
        EffectiveDate::parse_iso("2026-07-30").unwrap()
    }

    fn next_uuid_v7(&self) -> String {
        let value = self.sequence.fetch_add(1, Ordering::SeqCst) + 1;
        format!("01890f3e-8b9a-7cc2-98c2-{value:012x}")
    }
}

struct TestDatabase {
    directory: PathBuf,
    path: PathBuf,
    database: SqliteDatabase,
}

impl TestDatabase {
    async fn open(label: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let suffix = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let directory =
            std::env::temp_dir().join(format!("forge-{label}-{}-{suffix}", std::process::id()));
        fs::create_dir_all(&directory)?;
        let path = directory.join("forge.sqlite3");
        let database = SqliteDatabase::open(&path).await?;
        Ok(Self {
            directory,
            path,
            database,
        })
    }

    async fn inspection_pool(&self) -> Result<SqlitePool, sqlx::Error> {
        SqlitePool::connect(&sqlite_url(&self.path)).await
    }

    async fn close(self) {
        let pool = self.inspection_pool().await.ok();
        if let Some(pool) = pool {
            let _ = pool.execute("PRAGMA wal_checkpoint(TRUNCATE)").await;
            pool.close().await;
        }
        drop(self.database);
        let _cleanup_result = fs::remove_dir_all(self.directory);
    }
}

fn sqlite_url(path: &Path) -> String {
    format!("sqlite://{}", path.to_string_lossy().replace('\\', "/"))
}

fn binary_intent(name: &str) -> CreateHabitIntent {
    CreateHabitIntent {
        kind: HabitKind::Habit,
        tracking_mode: TrackingMode::Binary,
        name: name.into(),
        description: "".into(),
        private_notes: "".into(),
        icon: "check".into(),
        color: "accent".into(),
        parent_id: None,
        schedule: Schedule::Daily,
        timezone: TimeZoneId::parse("UTC").unwrap(),
        week_start: Weekday::Monday,
        target: CreateTarget::Binary,
        start_date: EffectiveDate::parse_iso("2026-07-30").unwrap(),
        end_date: None,
    }
}

fn measurable_intent(name: &str) -> CreateHabitIntent {
    let scale = DecimalScale::new(1).unwrap();
    CreateHabitIntent {
        kind: HabitKind::Habit,
        tracking_mode: TrackingMode::Measurable,
        name: name.into(),
        description: "".into(),
        private_notes: "".into(),
        icon: "glass".into(),
        color: "accent".into(),
        parent_id: None,
        schedule: Schedule::Daily,
        timezone: TimeZoneId::parse("UTC").unwrap(),
        week_start: Weekday::Monday,
        target: CreateTarget::Measurable {
            target: ScaledValue::from_scaled_units(80, scale),
            unit_name: "Glasses".into(),
            unit_symbol: "gl".into(),
            unit_dimension: UnitDimension::Volume,
        },
        start_date: EffectiveDate::parse_iso("2026-07-30").unwrap(),
        end_date: None,
    }
}

fn operation(value: u64) -> SyncOperationId {
    format!("01890f3e-8b9a-7cc2-a8c2-{value:012x}")
        .parse()
        .unwrap()
}

#[tokio::test]
async fn repository_creates_habit_generates_occurrence_and_reduces_binary_progress(
) -> Result<(), Box<dyn std::error::Error>> {
    let test_database = TestDatabase::open("core-repository").await?;
    let repository = test_database.database.core_tracking_repository();
    let service = CoreTrackingService::new(repository, DeterministicRuntime::default());

    let habit_id = service.create_habit(binary_intent("Read")).await?;
    let occurrences = service
        .list_current_due_open_occurrences(&TimeZoneId::parse("UTC")?, Weekday::Monday)
        .await?;
    assert_eq!(occurrences.len(), 1);
    assert_eq!(occurrences[0].habit_id, habit_id);

    let commit = service
        .record_binary_resolution(
            ProgressIntent {
                occurrence_id: occurrences[0].occurrence_id,
                operation_id: operation(1),
            },
            true,
        )
        .await?;
    assert!(!commit.duplicate);

    let refreshed = service
        .list_current_due_open_occurrences(&TimeZoneId::parse("UTC")?, Weekday::Monday)
        .await?;
    assert_eq!(
        refreshed[0].state,
        forge_domain::progress::ResolutionState::Success
    );
    assert_eq!(refreshed[0].successful_binary_units, 1);

    let pool = test_database.inspection_pool().await?;
    let table_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'",
    )
    .fetch_one(&pool)
    .await?;
    assert_eq!(
        table_count, 15,
        "schema_metadata and SQLx migrations plus 13 domain tables"
    );
    pool.close().await;
    test_database.close().await;
    Ok(())
}

#[tokio::test]
async fn duplicate_operation_is_idempotent_and_payload_reuse_is_rejected(
) -> Result<(), Box<dyn std::error::Error>> {
    let test_database = TestDatabase::open("idempotency").await?;
    let repository = test_database.database.core_tracking_repository();
    let service = CoreTrackingService::new(repository, DeterministicRuntime::default());
    service.create_habit(measurable_intent("Water")).await?;
    let occurrence = service
        .list_current_due_open_occurrences(&TimeZoneId::parse("UTC")?, Weekday::Monday)
        .await?
        .remove(0);
    let scale = DecimalScale::new(1)?;
    let intent = MeasurableProgressIntent {
        occurrence_id: occurrence.occurrence_id,
        operation_id: operation(2),
        amount: ScaledValue::from_scaled_units(20, scale),
    };
    assert!(!service.add_measurable_progress(intent).await?.duplicate);
    assert!(service.add_measurable_progress(intent).await?.duplicate);

    let conflicting = MeasurableProgressIntent {
        amount: ScaledValue::from_scaled_units(30, scale),
        ..intent
    };
    assert!(service.add_measurable_progress(conflicting).await.is_err());

    let pool = test_database.inspection_pool().await?;
    let event_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM progress_event")
        .fetch_one(&pool)
        .await?;
    let total: i64 =
        sqlx::query_scalar("SELECT resolved_scaled_integer FROM occurrence_resolution")
            .fetch_one(&pool)
            .await?;
    assert_eq!(event_count, 1);
    assert_eq!(total, 20);
    pool.close().await;
    test_database.close().await;
    Ok(())
}

#[tokio::test]
async fn projection_failure_rolls_back_progress_event_and_resolution_together(
) -> Result<(), Box<dyn std::error::Error>> {
    let test_database = TestDatabase::open("rollback").await?;
    let repository = test_database.database.core_tracking_repository();
    let service = CoreTrackingService::new(repository, DeterministicRuntime::default());
    service.create_habit(measurable_intent("Water")).await?;
    let occurrence = service
        .list_current_due_open_occurrences(&TimeZoneId::parse("UTC")?, Weekday::Monday)
        .await?
        .remove(0);

    let pool = test_database.inspection_pool().await?;
    pool.execute(
        r#"
        CREATE TRIGGER simulate_resolution_failure
        BEFORE INSERT ON occurrence_resolution
        BEGIN
            SELECT RAISE(ABORT, 'simulated projection failure');
        END
        "#,
    )
    .await?;
    let result = service
        .correct_measurable_total(MeasurableProgressIntent {
            occurrence_id: occurrence.occurrence_id,
            operation_id: operation(3),
            amount: ScaledValue::from_scaled_units(50, DecimalScale::new(1)?),
        })
        .await;
    assert!(result.is_err());

    let event_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM progress_event")
        .fetch_one(&pool)
        .await?;
    let resolution_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM occurrence_resolution")
        .fetch_one(&pool)
        .await?;
    let audit_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM edit_audit")
        .fetch_one(&pool)
        .await?;
    assert_eq!(event_count, 0);
    assert_eq!(resolution_count, 0);
    assert_eq!(audit_count, 0);

    pool.execute("DROP TRIGGER simulate_resolution_failure")
        .await?;
    pool.close().await;
    test_database.close().await;
    Ok(())
}

#[tokio::test]
async fn migrated_database_enforces_append_only_and_tombstone_delete_rules(
) -> Result<(), Box<dyn std::error::Error>> {
    let test_database = TestDatabase::open("constraints").await?;
    let repository = test_database.database.core_tracking_repository();
    let service = CoreTrackingService::new(repository, SystemCoreRuntime);
    let root_id = service.create_habit(binary_intent("Root")).await?;
    let mut child = binary_intent("Child");
    child.parent_id = Some(root_id);
    let child_id = service.create_habit(child).await?;
    let mut grandchild = binary_intent("Grandchild");
    grandchild.parent_id = Some(child_id);
    let grandchild_id = service.create_habit(grandchild).await?;
    let outsider_id = service.create_habit(binary_intent("Outsider")).await?;
    let pool = test_database.inspection_pool().await?;

    assert!(
        sqlx::query("UPDATE schedule_revision SET timezone = 'Africa/Cairo'")
            .execute(&pool)
            .await
            .is_err()
    );
    assert!(sqlx::query("DELETE FROM habit WHERE id = ?")
        .bind(root_id.to_string())
        .execute(&pool)
        .await
        .is_err());
    assert!(
        sqlx::query("UPDATE habit SET parent_habit_id = ? WHERE id = ?")
            .bind(grandchild_id.to_string())
            .bind(root_id.to_string())
            .execute(&pool)
            .await
            .is_err(),
        "database trigger rejects a parent cycle"
    );
    assert!(
        sqlx::query("UPDATE habit SET parent_habit_id = ? WHERE id = ?")
            .bind(grandchild_id.to_string())
            .bind(outsider_id.to_string())
            .execute(&pool)
            .await
            .is_err(),
        "database trigger rejects a fourth hierarchy level"
    );

    pool.close().await;
    test_database.close().await;
    Ok(())
}
