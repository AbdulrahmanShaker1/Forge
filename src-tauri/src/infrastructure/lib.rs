#![forbid(unsafe_code)]

mod core_tracking;

pub use core_tracking::{SqlxCoreTrackingRepository, SystemCoreRuntime};

use forge_application::{
    DatabaseStatus, DatabaseStatusError, DatabaseStatusFuture, DatabaseStatusPort,
};
use sqlx::{
    migrate::Migrator,
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous},
    SqlitePool,
};
use std::{path::Path, time::Duration};

pub const LAYER_NAME: &str = "infrastructure";
pub const APPLICATION_LAYER_NAME: &str = forge_application::LAYER_NAME;
pub const DOMAIN_LAYER_NAME: &str = forge_domain::LAYER_NAME;

static MIGRATOR: Migrator = sqlx::migrate!("../../migrations");

#[derive(Clone)]
pub struct SqliteDatabase {
    pool: SqlitePool,
}

impl SqliteDatabase {
    pub async fn open(database_path: &Path) -> Result<Self, sqlx::Error> {
        let options = SqliteConnectOptions::new()
            .filename(database_path)
            .create_if_missing(true)
            .foreign_keys(true)
            .journal_mode(SqliteJournalMode::Wal)
            .synchronous(SqliteSynchronous::Normal)
            .busy_timeout(Duration::from_secs(5));

        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .acquire_timeout(Duration::from_secs(5))
            .connect_with(options)
            .await?;

        MIGRATOR.run(&pool).await?;

        Ok(Self { pool })
    }

    pub fn status_repository(&self) -> SqlxDatabaseStatusRepository {
        SqlxDatabaseStatusRepository {
            pool: self.pool.clone(),
        }
    }

    pub fn core_tracking_repository(&self) -> SqlxCoreTrackingRepository {
        SqlxCoreTrackingRepository::new(self.pool.clone())
    }
}

#[derive(Clone)]
pub struct SqlxDatabaseStatusRepository {
    pool: SqlitePool,
}

impl DatabaseStatusPort for SqlxDatabaseStatusRepository {
    fn get_status(&self) -> DatabaseStatusFuture<'_> {
        Box::pin(async move {
            let schema_version = sqlx::query_scalar!(
                r#"
                SELECT MAX(version) AS "schema_version!: i64"
                FROM schema_metadata
                "#
            )
            .fetch_one(&self.pool)
            .await
            .map_err(|error| DatabaseStatusError::unavailable(error.to_string()))?;

            Ok(DatabaseStatus { schema_version })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };

    #[tokio::test]
    async fn fresh_database_is_created_migrated_and_configured(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let unique_suffix = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let test_directory = std::env::temp_dir().join(format!(
            "forge-sqlite-bootstrap-{}-{unique_suffix}",
            std::process::id()
        ));
        let database_path = test_directory.join("forge.sqlite3");

        assert_eq!(
            test_directory.parent(),
            Some(std::env::temp_dir().as_path())
        );
        fs::create_dir_all(&test_directory)?;
        assert!(!database_path.exists());

        let database = SqliteDatabase::open(&database_path).await?;
        let repository = database.status_repository();
        let status = repository.get_status().await?;
        let foreign_keys: i64 = sqlx::query_scalar("PRAGMA foreign_keys")
            .fetch_one(&database.pool)
            .await?;
        let journal_mode: String = sqlx::query_scalar("PRAGMA journal_mode")
            .fetch_one(&database.pool)
            .await?;
        let busy_timeout: i64 = sqlx::query_scalar("PRAGMA busy_timeout")
            .fetch_one(&database.pool)
            .await?;

        assert!(database_path.exists());
        assert_eq!(status.schema_version, 202_607_300_002);
        assert_eq!(foreign_keys, 1);
        assert_eq!(journal_mode.to_ascii_lowercase(), "wal");
        assert_eq!(busy_timeout, 5_000);

        sqlx::query("PRAGMA wal_checkpoint(TRUNCATE)")
            .execute(&database.pool)
            .await?;
        drop(repository);
        database.pool.close().await;
        drop(database);
        // Windows can retain SQLite file handles until the test process exits.
        // The uniquely named directory remains confined to the OS temp root.
        let _cleanup_result = fs::remove_dir_all(&test_directory);

        Ok(())
    }
}
