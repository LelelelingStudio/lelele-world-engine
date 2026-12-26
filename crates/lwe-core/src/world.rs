use crate::{ComponentEntry, ComponentSchema};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct EntityId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Lifecycle {
    Created,
    Running,
    Paused,
    Stopped,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldSnapshot {
    pub seed: u64,
    pub tick: u64,
    pub next_entity_id: u64,
    pub entities: Vec<EntityId>,
    #[serde(default)]
    pub component_schemas: Vec<ComponentSchema>,
    #[serde(default)]
    pub components: Vec<ComponentEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorldError {
    InvalidLifecycle(&'static str),
    TickOverflow,
    EntityIdExhausted,
    InvalidSnapshot,
    InvalidSchemaId,
    InvalidSchemaVersion,
    SchemaVersionConflict(String),
    UnknownSchema(String),
    UnknownEntity(EntityId),
    DuplicateComponent { entity: EntityId, schema_id: String },
    MissingComponent { entity: EntityId, schema_id: String },
    ComponentData(String),
}

impl std::fmt::Display for WorldError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidLifecycle(op) => {
                write!(f, "operation not allowed in current world state: {op}")
            }
            Self::TickOverflow => write!(f, "logical tick counter overflow"),
            Self::EntityIdExhausted => write!(f, "entity identifier space exhausted"),
            Self::InvalidSnapshot => {
                write!(f, "snapshot contains invalid world or component state")
            }
            Self::InvalidSchemaId => write!(f, "component schema ID must not be empty"),
            Self::InvalidSchemaVersion => {
                write!(f, "component schema version must be greater than zero")
            }
            Self::SchemaVersionConflict(id) => {
                write!(f, "component schema is already registered with another version: {id}")
            }
            Self::UnknownSchema(id) => write!(f, "component schema is not registered: {id}"),
            Self::UnknownEntity(id) => write!(f, "entity does not exist: {}", id.0),
            Self::DuplicateComponent { entity, schema_id } => {
                write!(f, "entity {} already has component {schema_id}", entity.0)
            }
            Self::MissingComponent { entity, schema_id } => {
                write!(f, "entity {} does not have component {schema_id}", entity.0)
            }
            Self::ComponentData(message) => write!(f, "invalid component data: {message}"),
        }
    }
}

impl std::error::Error for WorldError {}

#[derive(Debug, Clone)]
pub struct World {
    seed: u64,
    tick: u64,
    next_entity_id: u64,
    entities: BTreeSet<EntityId>,
    component_schemas: BTreeMap<String, u32>,
    components: BTreeMap<EntityId, BTreeMap<String, Value>>,
    lifecycle: Lifecycle,
}

impl World {
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            tick: 0,
            next_entity_id: 1,
            entities: BTreeSet::new(),
            component_schemas: BTreeMap::new(),
            components: BTreeMap::new(),
            lifecycle: Lifecycle::Created,
        }
    }

    pub fn start(&mut self) -> Result<(), WorldError> {
        if self.lifecycle != Lifecycle::Created {
            return Err(WorldError::InvalidLifecycle("start"));
        }
        self.lifecycle = Lifecycle::Running;
        Ok(())
    }

    pub fn pause(&mut self) -> Result<(), WorldError> {
        if self.lifecycle != Lifecycle::Running {
            return Err(WorldError::InvalidLifecycle("pause"));
        }
        self.lifecycle = Lifecycle::Paused;
        Ok(())
    }

    pub fn resume(&mut self) -> Result<(), WorldError> {
        if self.lifecycle != Lifecycle::Paused {
            return Err(WorldError::InvalidLifecycle("resume"));
        }
        self.lifecycle = Lifecycle::Running;
        Ok(())
    }

    pub fn stop(&mut self) -> Result<(), WorldError> {
        if !matches!(self.lifecycle, Lifecycle::Running | Lifecycle::Paused) {
            return Err(WorldError::InvalidLifecycle("stop"));
        }
        self.lifecycle = Lifecycle::Stopped;
        Ok(())
    }

    pub fn advance(&mut self, ticks: u64) -> Result<(), WorldError> {
        if self.lifecycle != Lifecycle::Running {
            return Err(WorldError::InvalidLifecycle("advance"));
        }
        self.tick = self
            .tick
            .checked_add(ticks)
            .ok_or(WorldError::TickOverflow)?;
        Ok(())
    }

    pub fn create_entity(&mut self) -> Result<EntityId, WorldError> {
        if !matches!(self.lifecycle, Lifecycle::Running | Lifecycle::Paused) {
            return Err(WorldError::InvalidLifecycle("create_entity"));
        }
        let id = EntityId(self.next_entity_id);
        self.next_entity_id = self
            .next_entity_id
            .checked_add(1)
            .ok_or(WorldError::EntityIdExhausted)?;
        self.entities.insert(id);
        Ok(id)
    }

    /// Register a stable component schema ID and its positive version.
    /// Re-registering the same ID/version is harmless; changing its version in-place is rejected.
    pub fn register_component_schema(
        &mut self,
        id: impl Into<String>,
        version: u32,
    ) -> Result<(), WorldError> {
        let id = id.into();
        if id.trim().is_empty() {
            return Err(WorldError::InvalidSchemaId);
        }
        if version == 0 {
            return Err(WorldError::InvalidSchemaVersion);
        }
        match self.component_schemas.get(&id) {
            Some(existing) if *existing != version => Err(WorldError::SchemaVersionConflict(id)),
            Some(_) => Ok(()),
            None => {
                self.component_schemas.insert(id, version);
                Ok(())
            }
        }
    }

    /// Attach one component. Component values are serialized before the world is mutated.
    pub fn attach_component<T: Serialize>(
        &mut self,
        entity: EntityId,
        schema_id: &str,
        value: &T,
    ) -> Result<(), WorldError> {
        self.ensure_component_target(entity, schema_id)?;
        self.ensure_component_mutable("attach_component")?;
        if self
            .components
            .get(&entity)
            .is_some_and(|items| items.contains_key(schema_id))
        {
            return Err(WorldError::DuplicateComponent {
                entity,
                schema_id: schema_id.to_owned(),
            });
        }
        let data = serde_json::to_value(value)
            .map_err(|error| WorldError::ComponentData(error.to_string()))?;
        self.components
            .entry(entity)
            .or_default()
            .insert(schema_id.to_owned(), data);
        Ok(())
    }

    /// Read a component by schema ID. The returned value is owned and cannot mutate the world.
    pub fn get_component<T: DeserializeOwned>(
        &self,
        entity: EntityId,
        schema_id: &str,
    ) -> Result<Option<T>, WorldError> {
        self.ensure_component_target(entity, schema_id)?;
        let Some(data) = self
            .components
            .get(&entity)
            .and_then(|items| items.get(schema_id))
        else {
            return Ok(None);
        };
        serde_json::from_value(data.clone())
            .map(Some)
            .map_err(|error| WorldError::ComponentData(error.to_string()))
    }

    /// Replace an existing component after successfully serializing the new value.
    pub fn update_component<T: Serialize>(
        &mut self,
        entity: EntityId,
        schema_id: &str,
        value: &T,
    ) -> Result<(), WorldError> {
        self.ensure_component_target(entity, schema_id)?;
        self.ensure_component_mutable("update_component")?;
        if !self
            .components
            .get(&entity)
            .is_some_and(|items| items.contains_key(schema_id))
        {
            return Err(WorldError::MissingComponent {
                entity,
                schema_id: schema_id.to_owned(),
            });
        }
        let data = serde_json::to_value(value)
            .map_err(|error| WorldError::ComponentData(error.to_string()))?;
        self.components
            .get_mut(&entity)
            .expect("component owner checked")
            .insert(schema_id.to_owned(), data);
        Ok(())
    }

    /// Remove a component. Returns false when the entity has no component of this schema.
    pub fn remove_component(
        &mut self,
        entity: EntityId,
        schema_id: &str,
    ) -> Result<bool, WorldError> {
        self.ensure_component_target(entity, schema_id)?;
        self.ensure_component_mutable("remove_component")?;
        let removed = self
            .components
            .get_mut(&entity)
            .is_some_and(|items| items.remove(schema_id).is_some());
        if self
            .components
            .get(&entity)
            .is_some_and(BTreeMap::is_empty)
        {
            self.components.remove(&entity);
        }
        Ok(removed)
    }

    /// Return matching entity IDs in ascending ID order.
    pub fn entities_with_component(&self, schema_id: &str) -> Result<Vec<EntityId>, WorldError> {
        if !self.component_schemas.contains_key(schema_id) {
            return Err(WorldError::UnknownSchema(schema_id.to_owned()));
        }
        Ok(self
            .components
            .iter()
            .filter_map(|(entity, items)| items.contains_key(schema_id).then_some(*entity))
            .collect())
    }

    pub fn component_count(&self) -> usize {
        self.components.values().map(BTreeMap::len).sum()
    }

    fn ensure_component_mutable(&self, operation: &'static str) -> Result<(), WorldError> {
        if !matches!(self.lifecycle, Lifecycle::Running | Lifecycle::Paused) {
            return Err(WorldError::InvalidLifecycle(operation));
        }
        Ok(())
    }

    fn ensure_component_target(
        &self,
        entity: EntityId,
        schema_id: &str,
    ) -> Result<(), WorldError> {
        if !self.entities.contains(&entity) {
            return Err(WorldError::UnknownEntity(entity));
        }
        if !self.component_schemas.contains_key(schema_id) {
            return Err(WorldError::UnknownSchema(schema_id.to_owned()));
        }
        Ok(())
    }

    pub fn tick(&self) -> u64 {
        self.tick
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    pub fn entity_count(&self) -> usize {
        self.entities.len()
    }

    pub fn next_entity_id(&self) -> u64 {
        self.next_entity_id
    }

    pub fn snapshot(&self) -> WorldSnapshot {
        let component_schemas = self
            .component_schemas
            .iter()
            .map(|(id, version)| ComponentSchema {
                id: id.clone(),
                version: *version,
            })
            .collect();
        let components = self
            .components
            .iter()
            .flat_map(|(entity, items)| {
                items.iter().map(move |(schema_id, data)| ComponentEntry {
                    entity: *entity,
                    schema_id: schema_id.clone(),
                    schema_version: self.component_schemas[schema_id],
                    data: data.clone(),
                })
            })
            .collect();
        WorldSnapshot {
            seed: self.seed,
            tick: self.tick,
            next_entity_id: self.next_entity_id,
            entities: self.entities.iter().copied().collect(),
            component_schemas,
            components,
        }
    }

    pub fn from_snapshot(snapshot: WorldSnapshot) -> Result<Self, WorldError> {
        let original_len = snapshot.entities.len();
        let entities: BTreeSet<_> = snapshot.entities.into_iter().collect();
        let max_id = entities.iter().next_back().map(|id| id.0).unwrap_or(0);
        if entities.len() != original_len
            || snapshot.next_entity_id == 0
            || max_id >= snapshot.next_entity_id
        {
            return Err(WorldError::InvalidSnapshot);
        }

        let mut component_schemas = BTreeMap::new();
        for schema in snapshot.component_schemas {
            if schema.id.trim().is_empty()
                || schema.version == 0
                || component_schemas
                    .insert(schema.id, schema.version)
                    .is_some()
            {
                return Err(WorldError::InvalidSnapshot);
            }
        }

        let mut components: BTreeMap<EntityId, BTreeMap<String, Value>> = BTreeMap::new();
        for component in snapshot.components {
            if !entities.contains(&component.entity)
                || component_schemas.get(&component.schema_id) != Some(&component.schema_version)
                || components
                    .entry(component.entity)
                    .or_default()
                    .insert(component.schema_id, component.data)
                    .is_some()
            {
                return Err(WorldError::InvalidSnapshot);
            }
        }

        Ok(Self {
            seed: snapshot.seed,
            tick: snapshot.tick,
            next_entity_id: snapshot.next_entity_id,
            entities,
            component_schemas,
            components,
            lifecycle: Lifecycle::Paused,
        })
    }
}
