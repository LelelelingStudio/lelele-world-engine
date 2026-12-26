use crate::{
    ComponentEntry, ComponentRegistry, ComponentSchema, Event, EventProcessError,
    EventProcessReport, EventQueue, EventQueueError, EventQueueSnapshot, EventRegistry,
    SystemError, SystemSchedule,
};
use hecs::{Entity as HecsEntity, World as HecsWorld};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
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
    #[serde(default)]
    pub event_queue: EventQueueSnapshot,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TickReport {
    pub tick: u64,
    pub processed_event_sequences: Vec<u64>,
    pub executed_systems: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TickError {
    World(WorldError),
    Events(EventProcessError),
    Systems(SystemError),
}

impl std::fmt::Display for TickError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::World(error) => write!(f, "world tick failed: {error}"),
            Self::Events(error) => write!(f, "event phase failed: {error}"),
            Self::Systems(error) => write!(f, "system phase failed: {error}"),
        }
    }
}

impl std::error::Error for TickError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::World(error) => Some(error),
            Self::Events(error) => Some(error),
            Self::Systems(error) => Some(error),
        }
    }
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
    ComponentTypeMismatch(String),
    ComponentTypeAlreadyRegistered(String),
    InvalidComponentQuery,
    UndeclaredComponentRead(String),
    UndeclaredComponentWrite(String),
    UnknownSchema(String),
    UnknownEntity(EntityId),
    DuplicateComponent { entity: EntityId, schema_id: String },
    MissingComponent { entity: EntityId, schema_id: String },
    ComponentData(String),
    EventPayload(String),
    EventQueue(EventQueueError),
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
                write!(
                    f,
                    "component schema is already registered with another version: {id}"
                )
            }
            Self::ComponentTypeMismatch(id) => {
                write!(f, "component type does not match registered schema: {id}")
            }
            Self::ComponentTypeAlreadyRegistered(id) => {
                write!(f, "component type is already registered as: {id}")
            }
            Self::InvalidComponentQuery => {
                write!(
                    f,
                    "component query cannot borrow the same type mutably and immutably"
                )
            }
            Self::UndeclaredComponentRead(id) => {
                write!(
                    f,
                    "system attempted to read undeclared component schema: {id}"
                )
            }
            Self::UndeclaredComponentWrite(id) => {
                write!(
                    f,
                    "system attempted to write undeclared component schema: {id}"
                )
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
            Self::EventPayload(message) => write!(f, "invalid event payload: {message}"),
            Self::EventQueue(error) => write!(f, "invalid event queue: {error}"),
        }
    }
}

impl std::error::Error for WorldError {}

pub struct World {
    seed: u64,
    tick: u64,
    next_entity_id: u64,
    entities: BTreeMap<EntityId, HecsEntity>,
    external_ids: HashMap<HecsEntity, EntityId>,
    runtime: HecsWorld,
    registry: ComponentRegistry,
    event_queue: EventQueue,
    lifecycle: Lifecycle,
}

impl std::fmt::Debug for World {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("World")
            .field("seed", &self.seed)
            .field("tick", &self.tick)
            .field("entity_count", &self.entities.len())
            .field("component_count", &self.component_count())
            .finish()
    }
}

impl World {
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            tick: 0,
            next_entity_id: 1,
            entities: BTreeMap::new(),
            external_ids: HashMap::new(),
            runtime: HecsWorld::new(),
            registry: ComponentRegistry::default(),
            event_queue: EventQueue::default(),
            lifecycle: Lifecycle::Created,
        }
    }

    pub fn register_component_schema<T>(
        &mut self,
        id: impl Into<String>,
        version: u32,
    ) -> Result<(), WorldError>
    where
        T: hecs::Component + Serialize + DeserializeOwned + Clone,
    {
        self.registry.register::<T>(id, version)
    }

    /// A clone of the typed registry required to restore this world's snapshots.
    pub fn component_registry(&self) -> ComponentRegistry {
        self.registry.clone()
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

    /// Advance the logical clock only; this method does not process queued events.
    /// Use advance_with_events when due-event processing is required.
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

    /// Run one deterministic simulation tick in this phase order:
    /// 1. increment the logical tick; 2. process due events; 3. run scheduled systems.
    pub fn step(
        &mut self,
        systems: &mut SystemSchedule,
        events: &mut EventRegistry,
        max_events_per_tick: usize,
    ) -> Result<TickReport, TickError> {
        if max_events_per_tick == 0 {
            return Err(TickError::Events(EventProcessError::InvalidBudget));
        }
        self.ensure_running().map_err(TickError::World)?;
        self.tick = self
            .tick
            .checked_add(1)
            .ok_or(TickError::World(WorldError::TickOverflow))?;

        let event_report = events
            .process_due(self, max_events_per_tick)
            .map_err(TickError::Events)?;
        let system_report = systems.run(self).map_err(TickError::Systems)?;
        Ok(TickReport {
            tick: self.tick,
            processed_event_sequences: event_report.processed_sequences,
            executed_systems: system_report.executed_systems,
        })
    }

    /// Run multiple complete ticks. Earlier successful ticks remain applied if a later tick fails.
    pub fn run_ticks(
        &mut self,
        count: u64,
        systems: &mut SystemSchedule,
        events: &mut EventRegistry,
        max_events_per_tick: usize,
    ) -> Result<Vec<TickReport>, TickError> {
        let mut reports = Vec::new();
        for _ in 0..count {
            reports.push(self.step(systems, events, max_events_per_tick)?);
        }
        Ok(reports)
    }

    /// Advance one tick at a time and process due events with a bounded per-tick budget.
    pub fn advance_with_events(
        &mut self,
        ticks: u64,
        registry: &mut EventRegistry,
        max_events_per_tick: usize,
    ) -> Result<Vec<EventProcessReport>, EventProcessError> {
        if max_events_per_tick == 0 {
            return Err(EventProcessError::InvalidBudget);
        }
        self.ensure_running().map_err(EventProcessError::World)?;
        let mut reports = Vec::new();
        for _ in 0..ticks {
            self.tick = self
                .tick
                .checked_add(1)
                .ok_or(EventProcessError::World(WorldError::TickOverflow))?;
            reports.push(registry.process_due(self, max_events_per_tick)?);
        }
        Ok(reports)
    }

    /// Schedule a versioned event for a logical tick.
    pub fn schedule_event<T: Serialize>(
        &mut self,
        tick: u64,
        priority: i32,
        event_type: impl Into<String>,
        schema_version: u32,
        payload: &T,
    ) -> Result<u64, WorldError> {
        self.ensure_component_mutable("schedule_event")?;
        self.event_queue
            .schedule(tick, priority, event_type, schema_version, payload)
            .map_err(WorldError::EventQueue)
    }

    pub fn pending_event_count(&self) -> usize {
        self.event_queue.len()
    }

    pub fn cancel_event(&mut self, sequence: u64) -> Result<bool, WorldError> {
        self.ensure_component_mutable("cancel_event")?;
        Ok(self.event_queue.cancel(sequence))
    }

    pub(crate) fn pop_next_due_event(&mut self) -> Option<Event> {
        self.event_queue.pop_next_due(self.tick)
    }

    pub(crate) fn has_due_event(&self) -> bool {
        self.event_queue.has_due(self.tick)
    }

    pub(crate) fn requeue_event(&mut self, event: Event) {
        self.event_queue.requeue(event);
    }

    pub fn create_entity(&mut self) -> Result<EntityId, WorldError> {
        if !matches!(self.lifecycle, Lifecycle::Running | Lifecycle::Paused) {
            return Err(WorldError::InvalidLifecycle("create_entity"));
        }
        let id = EntityId(self.next_entity_id);
        let next_entity_id = self
            .next_entity_id
            .checked_add(1)
            .ok_or(WorldError::EntityIdExhausted)?;
        let internal = self.runtime.spawn(());
        self.next_entity_id = next_entity_id;
        self.entities.insert(id, internal);
        self.external_ids.insert(internal, id);
        Ok(id)
    }

    pub fn attach_component<T: hecs::Component + Serialize + DeserializeOwned + Clone>(
        &mut self,
        entity: EntityId,
        schema_id: &str,
        value: &T,
    ) -> Result<(), WorldError> {
        self.ensure_component_mutable("attach_component")?;
        let internal = self.internal_entity(entity)?;
        let registration = self.registry.registration::<T>(schema_id)?;
        if (registration.has_component)(&self.runtime, internal) {
            return Err(WorldError::DuplicateComponent {
                entity,
                schema_id: schema_id.to_owned(),
            });
        }
        self.runtime
            .insert_one(internal, value.clone())
            .map_err(|_| WorldError::UnknownEntity(entity))?;
        Ok(())
    }

    pub fn get_component<T: hecs::Component + Serialize + DeserializeOwned + Clone>(
        &self,
        entity: EntityId,
        schema_id: &str,
    ) -> Result<Option<T>, WorldError> {
        let internal = self.internal_entity(entity)?;
        self.registry.registration::<T>(schema_id)?;
        Ok(self
            .runtime
            .get::<&T>(internal)
            .ok()
            .map(|component| (*component).clone()))
    }

    pub fn update_component<T: hecs::Component + Serialize + DeserializeOwned + Clone>(
        &mut self,
        entity: EntityId,
        schema_id: &str,
        value: &T,
    ) -> Result<(), WorldError> {
        self.ensure_component_mutable("update_component")?;
        let internal = self.internal_entity(entity)?;
        let registration = self.registry.registration::<T>(schema_id)?;
        if !(registration.has_component)(&self.runtime, internal) {
            return Err(WorldError::MissingComponent {
                entity,
                schema_id: schema_id.to_owned(),
            });
        }
        self.runtime
            .insert_one(internal, value.clone())
            .map_err(|_| WorldError::UnknownEntity(entity))?;
        Ok(())
    }

    pub fn remove_component<T: hecs::Component + Serialize + DeserializeOwned + Clone>(
        &mut self,
        entity: EntityId,
        schema_id: &str,
    ) -> Result<bool, WorldError> {
        self.ensure_component_mutable("remove_component")?;
        let internal = self.internal_entity(entity)?;
        let registration = self.registry.registration::<T>(schema_id)?;
        if !(registration.has_component)(&self.runtime, internal) {
            return Ok(false);
        }
        self.runtime
            .remove_one::<T>(internal)
            .map(|_| true)
            .map_err(|_| WorldError::InvalidSnapshot)
    }

    /// Return matching entity IDs in ascending external ID order.
    pub fn entities_with_component(&self, schema_id: &str) -> Result<Vec<EntityId>, WorldError> {
        self.registry
            .query_entities(schema_id, &self.runtime, &self.external_ids)
    }

    /// Iterate matching entities in stable external-ID order while mutating one component.
    ///
    /// This is the preferred hot-path API for simulation systems: it avoids per-entity
    /// serialization, cloning, and repeated entity lookups.
    pub fn for_each2_mut<A, B, F>(
        &mut self,
        schema_a: &str,
        schema_b: &str,
        mut operation: F,
    ) -> Result<(), WorldError>
    where
        A: hecs::Component + Serialize + DeserializeOwned + Clone,
        B: hecs::Component + Serialize + DeserializeOwned + Clone,
        F: FnMut(EntityId, &mut A, &B),
    {
        self.ensure_component_mutable("for_each2_mut")?;
        self.registry.registration::<A>(schema_a)?;
        self.registry.registration::<B>(schema_b)?;
        if std::any::TypeId::of::<A>() == std::any::TypeId::of::<B>() {
            return Err(WorldError::InvalidComponentQuery);
        }

        let reverse = &self.external_ids;
        let mut rows = self
            .runtime
            .query_mut::<(HecsEntity, &mut A, &B)>()
            .into_iter()
            .map(|(internal, component_a, component_b)| {
                let external = *reverse
                    .get(&internal)
                    .expect("every live runtime entity has an external ID");
                (external, component_a, component_b)
            })
            .collect::<Vec<_>>();
        rows.sort_unstable_by_key(|(entity, _, _)| *entity);

        for (entity, component_a, component_b) in rows {
            operation(entity, component_a, component_b);
        }
        Ok(())
    }

    pub fn component_count(&self) -> usize {
        self.registry.component_count(&self.runtime)
    }

    pub(crate) fn ensure_running(&self) -> Result<(), WorldError> {
        if self.lifecycle != Lifecycle::Running {
            return Err(WorldError::InvalidLifecycle("run_systems"));
        }
        Ok(())
    }

    pub(crate) fn has_component_schema(&self, schema_id: &str) -> bool {
        self.registry.contains_schema(schema_id)
    }

    fn ensure_component_mutable(&self, operation: &'static str) -> Result<(), WorldError> {
        if !matches!(self.lifecycle, Lifecycle::Running | Lifecycle::Paused) {
            return Err(WorldError::InvalidLifecycle(operation));
        }
        Ok(())
    }

    fn internal_entity(&self, entity: EntityId) -> Result<HecsEntity, WorldError> {
        self.entities
            .get(&entity)
            .copied()
            .ok_or(WorldError::UnknownEntity(entity))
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

    pub fn snapshot(&self) -> Result<WorldSnapshot, WorldError> {
        let components = self
            .registry
            .serialize_all(&self.runtime, &self.external_ids)?;
        Ok(WorldSnapshot {
            seed: self.seed,
            tick: self.tick,
            next_entity_id: self.next_entity_id,
            entities: self.entities.keys().copied().collect(),
            component_schemas: self.registry.schemas().collect(),
            components,
            event_queue: self.event_queue.snapshot(),
        })
    }

    pub fn from_snapshot(
        snapshot: WorldSnapshot,
        registry: &ComponentRegistry,
    ) -> Result<Self, WorldError> {
        let original_len = snapshot.entities.len();
        let entities: BTreeSet<_> = snapshot.entities.iter().copied().collect();
        let max_id = entities.iter().next_back().map(|id| id.0).unwrap_or(0);
        if entities.len() != original_len
            || snapshot.next_entity_id == 0
            || max_id >= snapshot.next_entity_id
        {
            return Err(WorldError::InvalidSnapshot);
        }

        let mut declared_schemas = BTreeMap::new();
        for schema in snapshot.component_schemas {
            if schema.id.trim().is_empty()
                || schema.version == 0
                || declared_schemas
                    .insert(schema.id.clone(), schema.version)
                    .is_some()
            {
                return Err(WorldError::InvalidSnapshot);
            }
            let registration = registry
                .registration_by_id(&schema.id)
                .map_err(|_| WorldError::InvalidSnapshot)?;
            if registration.version != schema.version {
                return Err(WorldError::InvalidSnapshot);
            }
        }

        let event_queue =
            EventQueue::from_snapshot(snapshot.event_queue).map_err(WorldError::EventQueue)?;
        let mut world = Self::new(snapshot.seed);
        world.tick = snapshot.tick;
        world.event_queue = event_queue;
        world.next_entity_id = snapshot.next_entity_id;
        world.registry = registry.clone();
        world.lifecycle = Lifecycle::Paused;

        for external in entities {
            let internal = world.runtime.spawn(());
            world.entities.insert(external, internal);
            world.external_ids.insert(internal, external);
        }

        for component in snapshot.components {
            if declared_schemas.get(&component.schema_id) != Some(&component.schema_version) {
                return Err(WorldError::InvalidSnapshot);
            }
            let internal = world
                .entities
                .get(&component.entity)
                .copied()
                .ok_or(WorldError::InvalidSnapshot)?;
            world.registry.deserialize_one(
                &component.schema_id,
                &mut world.runtime,
                internal,
                &component.data,
            )?;
        }

        Ok(world)
    }
}
