use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Stable, application-owned component identity and schema version.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ComponentSchema {
    pub id: String,
    pub version: u32,
}

/// A component value stored as validated, versioned JSON data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComponentEntry {
    pub entity: crate::EntityId,
    pub schema_id: String,
    pub schema_version: u32,
    pub data: Value,
}
