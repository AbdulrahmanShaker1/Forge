//! Strong identifiers shared by Forge domain entities.
//!
//! Domain identifiers accept only RFC 4122 UUID version 7 values. Generation is
//! deliberately outside this pure crate so clocks and entropy can be injected at
//! the application boundary.

use std::{error::Error, fmt, str::FromStr};
use uuid::{Uuid, Variant};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum IdentifierError {
    InvalidUuid(String),
    NotVersionSeven(String),
    NotRfc4122(String),
}

impl fmt::Display for IdentifierError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidUuid(value) => write!(formatter, "\"{value}\" is not a valid UUID"),
            Self::NotVersionSeven(value) => {
                write!(formatter, "\"{value}\" is not a UUID version 7 identifier")
            }
            Self::NotRfc4122(value) => {
                write!(formatter, "\"{value}\" does not use the RFC 4122 variant")
            }
        }
    }
}

impl Error for IdentifierError {}

macro_rules! domain_id {
    ($name:ident) => {
        #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
        pub struct $name(Uuid);

        impl $name {
            pub fn parse(value: &str) -> Result<Self, IdentifierError> {
                let uuid = Uuid::parse_str(value)
                    .map_err(|_| IdentifierError::InvalidUuid(value.to_owned()))?;

                if uuid.get_version_num() != 7 {
                    return Err(IdentifierError::NotVersionSeven(value.to_owned()));
                }
                if uuid.get_variant() != Variant::RFC4122 {
                    return Err(IdentifierError::NotRfc4122(value.to_owned()));
                }

                Ok(Self(uuid))
            }

            pub const fn as_uuid(self) -> Uuid {
                self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(formatter)
            }
        }

        impl FromStr for $name {
            type Err = IdentifierError;

            fn from_str(value: &str) -> Result<Self, Self::Err> {
                Self::parse(value)
            }
        }
    };
}

domain_id!(ActorId);
domain_id!(CategoryId);
domain_id!(DeviceId);
domain_id!(EditAuditId);
domain_id!(HabitId);
domain_id!(HabitRevisionId);
domain_id!(OccurrenceId);
domain_id!(OccurrenceNoteId);
domain_id!(OccurrenceResolutionId);
domain_id!(ProgressEventId);
domain_id!(ScheduleRevisionId);
domain_id!(SyncOperationId);
domain_id!(TargetRevisionId);
domain_id!(UnitDefinitionId);
domain_id!(WorkspaceId);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_rfc4122_uuid_v7_values() {
        let valid = "01890f3e-8b9a-7cc2-98c2-1f1f8d66c123";
        assert_eq!(
            HabitId::parse(valid).expect("valid UUIDv7").to_string(),
            valid
        );

        assert!(matches!(
            HabitId::parse("550e8400-e29b-41d4-a716-446655440000"),
            Err(IdentifierError::NotVersionSeven(_))
        ));
        assert!(matches!(
            HabitId::parse("not-a-uuid"),
            Err(IdentifierError::InvalidUuid(_))
        ));
    }
}
