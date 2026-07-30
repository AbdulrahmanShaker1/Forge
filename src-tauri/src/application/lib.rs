#![forbid(unsafe_code)]

mod core_tracking;

pub use core_tracking::*;
pub use forge_domain::{
    habit::{HabitKind, TrackingMode},
    identity::{HabitId, OccurrenceId, SyncOperationId},
    measurement::{DecimalScale, ScaledValue},
    progress::ResolutionState,
    revision::UnitDimension,
    schedule::{MonthDay, Schedule, WeekdaySet, WeeklyQuota},
    statistics::OccurrenceStanding,
    temporal::{EffectiveDate, TimeZoneId, Weekday},
};

use std::{
    error::Error,
    fmt::{Display, Formatter},
    future::Future,
    pin::Pin,
    sync::Arc,
};

pub const LAYER_NAME: &str = "application";
pub const DOMAIN_LAYER_NAME: &str = forge_domain::LAYER_NAME;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DatabaseStatus {
    pub schema_version: i64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DatabaseStatusError {
    message: String,
}

impl DatabaseStatusError {
    pub fn unavailable(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl Display for DatabaseStatusError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl Error for DatabaseStatusError {}

pub type DatabaseStatusFuture<'a> =
    Pin<Box<dyn Future<Output = Result<DatabaseStatus, DatabaseStatusError>> + Send + 'a>>;

pub trait DatabaseStatusPort: Send + Sync {
    fn get_status(&self) -> DatabaseStatusFuture<'_>;
}

#[derive(Clone)]
pub struct DatabaseStatusService {
    port: Arc<dyn DatabaseStatusPort>,
}

impl DatabaseStatusService {
    pub fn new(port: impl DatabaseStatusPort + 'static) -> Self {
        Self {
            port: Arc::new(port),
        }
    }

    pub async fn get_status(&self) -> Result<DatabaseStatus, DatabaseStatusError> {
        self.port.get_status().await
    }
}
