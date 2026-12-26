use crate::{EntityId, World, WorldError};
use serde::{de::DeserializeOwned, Serialize};
use std::collections::BTreeSet;

/// Declares the component schemas a system reads and writes.
///
/// System closures receive a SystemContext rather than direct World access. The context checks
/// these declarations for every component operation it exposes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SystemAccess {
    reads: BTreeSet<String>,
    writes: BTreeSet<String>,
}

impl SystemAccess {
    pub fn read(mut self, schema_id: impl Into<String>) -> Self {
        self.reads.insert(schema_id.into());
        self
    }

    pub fn write(mut self, schema_id: impl Into<String>) -> Self {
        self.writes.insert(schema_id.into());
        self
    }

    fn validate(&self) -> Result<(), SystemError> {
        if self
            .reads
            .iter()
            .chain(self.writes.iter())
            .any(|schema_id| schema_id.trim().is_empty())
        {
            return Err(SystemError::InvalidSchemaId);
        }
        if let Some(schema_id) = self.reads.intersection(&self.writes).next() {
            return Err(SystemError::ReadWriteConflict(schema_id.clone()));
        }
        Ok(())
    }
}

/// Restricted access to a World while one scheduled system is running.
pub struct SystemContext<'a> {
    world: &'a mut World,
    access: &'a SystemAccess,
}

impl SystemContext<'_> {
    fn require_read(&self, schema_id: &str) -> Result<(), WorldError> {
        if self.access.reads.contains(schema_id) {
            Ok(())
        } else {
            Err(WorldError::UndeclaredComponentRead(schema_id.to_owned()))
        }
    }

    fn require_write(&self, schema_id: &str) -> Result<(), WorldError> {
        if self.access.writes.contains(schema_id) {
            Ok(())
        } else {
            Err(WorldError::UndeclaredComponentWrite(schema_id.to_owned()))
        }
    }

    pub fn tick(&self) -> u64 {
        self.world.tick()
    }

    pub fn entity_count(&self) -> usize {
        self.world.entity_count()
    }

    pub fn get_component<T>(
        &self,
        entity: EntityId,
        schema_id: &str,
    ) -> Result<Option<T>, WorldError>
    where
        T: hecs::Component + Serialize + DeserializeOwned + Clone,
    {
        self.require_read(schema_id)?;
        self.world.get_component(entity, schema_id)
    }

    pub fn update_component<T>(
        &mut self,
        entity: EntityId,
        schema_id: &str,
        value: &T,
    ) -> Result<(), WorldError>
    where
        T: hecs::Component + Serialize + DeserializeOwned + Clone,
    {
        self.require_write(schema_id)?;
        self.world.update_component(entity, schema_id, value)
    }

    pub fn entities_with_component(
        &self,
        schema_id: &str,
    ) -> Result<Vec<EntityId>, WorldError> {
        self.require_read(schema_id)?;
        self.world.entities_with_component(schema_id)
    }

    /// Mutate one declared component while reading another declared component.
    pub fn for_each2_mut<A, B, F>(
        &mut self,
        write_schema: &str,
        read_schema: &str,
        operation: F,
    ) -> Result<(), WorldError>
    where
        A: hecs::Component + Serialize + DeserializeOwned + Clone,
        B: hecs::Component + Serialize + DeserializeOwned + Clone,
        F: FnMut(EntityId, &mut A, &B),
    {
        self.require_write(write_schema)?;
        self.require_read(read_schema)?;
        self.world
            .for_each2_mut::<A, B, F>(write_schema, read_schema, operation)
    }
}

type SystemRunner = Box<dyn for<'a> FnMut(&mut SystemContext<'a>) -> Result<(), WorldError>>;

struct SystemEntry {
    name: String,
    order: i32,
    sequence: u64,
    access: SystemAccess,
    run: SystemRunner,
}

/// A deterministic, sequential system schedule.
///
/// Systems run by ascending explicit order, then by registration sequence. The first error stops
/// the schedule; earlier successful systems are reported and their changes are not rolled back.
#[derive(Default)]
pub struct SystemSchedule {
    next_sequence: u64,
    systems: Vec<SystemEntry>,
}

impl std::fmt::Debug for SystemSchedule {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let systems = self
            .systems
            .iter()
            .map(|system| (&system.name, system.order, system.sequence, &system.access))
            .collect::<Vec<_>>();
        f.debug_struct("SystemSchedule")
            .field("systems", &systems)
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemRunReport {
    pub executed_systems: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SystemError {
    InvalidSystemName,
    InvalidSchemaId,
    DuplicateSystemName(String),
    ReadWriteConflict(String),
    SequenceExhausted,
    World(WorldError),
    UnknownSchema {
        system: String,
        schema_id: String,
        completed_systems: Vec<String>,
    },
    ExecutionFailed {
        system: String,
        completed_systems: Vec<String>,
        source: WorldError,
    },
}

impl std::fmt::Display for SystemError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidSystemName => write!(f, "system name must not be empty"),
            Self::InvalidSchemaId => {
                write!(f, "system access contains an empty component schema ID")
            }
            Self::DuplicateSystemName(name) => {
                write!(f, "system name is already registered: {name}")
            }
            Self::ReadWriteConflict(schema) => {
                write!(
                    f,
                    "system cannot declare the same schema as both read and write: {schema}"
                )
            }
            Self::SequenceExhausted => write!(f, "system registration sequence exhausted"),
            Self::World(error) => write!(f, "world is not ready to run systems: {error}"),
            Self::UnknownSchema {
                system, schema_id, ..
            } => write!(
                f,
                "system {system} references an unknown component schema: {schema_id}"
            ),
            Self::ExecutionFailed { system, source, .. } => {
                write!(f, "system {system} failed: {source}")
            }
        }
    }
}

impl std::error::Error for SystemError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::World(error) => Some(error),
            Self::ExecutionFailed { source, .. } => Some(source),
            _ => None,
        }
    }
}

impl SystemSchedule {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_system<F>(
        &mut self,
        name: impl Into<String>,
        order: i32,
        access: SystemAccess,
        run: F,
    ) -> Result<(), SystemError>
    where
        F: for<'a> FnMut(&mut SystemContext<'a>) -> Result<(), WorldError> + 'static,
    {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(SystemError::InvalidSystemName);
        }
        if self.systems.iter().any(|system| system.name == name) {
            return Err(SystemError::DuplicateSystemName(name));
        }
        access.validate()?;

        let sequence = self.next_sequence;
        self.next_sequence = self
            .next_sequence
            .checked_add(1)
            .ok_or(SystemError::SequenceExhausted)?;
        self.systems.push(SystemEntry {
            name,
            order,
            sequence,
            access,
            run: Box::new(run),
        });
        Ok(())
    }

    pub fn run(&mut self, world: &mut World) -> Result<SystemRunReport, SystemError> {
        world.ensure_running().map_err(SystemError::World)?;

        let mut indices = (0..self.systems.len()).collect::<Vec<_>>();
        indices.sort_unstable_by_key(|index| {
            let system = &self.systems[*index];
            (system.order, system.sequence)
        });

        let mut completed = Vec::with_capacity(indices.len());
        for index in indices {
            let system = &mut self.systems[index];
            for schema_id in system.access.reads.union(&system.access.writes) {
                if !world.has_component_schema(schema_id) {
                    return Err(SystemError::UnknownSchema {
                        system: system.name.clone(),
                        schema_id: schema_id.clone(),
                        completed_systems: completed,
                    });
                }
            }

            let result = {
                let mut context = SystemContext {
                    world,
                    access: &system.access,
                };
                (system.run)(&mut context)
            };
            if let Err(source) = result {
                return Err(SystemError::ExecutionFailed {
                    system: system.name.clone(),
                    completed_systems: completed,
                    source,
                });
            }
            completed.push(system.name.clone());
        }

        Ok(SystemRunReport {
            executed_systems: completed,
        })
    }

    pub fn len(&self) -> usize {
        self.systems.len()
    }

    pub fn is_empty(&self) -> bool {
        self.systems.is_empty()
    }
}
