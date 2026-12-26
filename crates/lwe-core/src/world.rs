use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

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
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorldError {
    InvalidLifecycle(&'static str),
    TickOverflow,
    EntityIdExhausted,
    InvalidSnapshot,
}

impl std::fmt::Display for WorldError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidLifecycle(op) => {
                write!(f, "operation not allowed in current world state: {op}")
            }
            Self::TickOverflow => write!(f, "logical tick counter overflow"),
            Self::EntityIdExhausted => write!(f, "entity identifier space exhausted"),
            Self::InvalidSnapshot => write!(f, "snapshot contains invalid entity allocator state"),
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
    lifecycle: Lifecycle,
}

impl World {
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            tick: 0,
            next_entity_id: 1,
            entities: BTreeSet::new(),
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
        WorldSnapshot {
            seed: self.seed,
            tick: self.tick,
            next_entity_id: self.next_entity_id,
            entities: self.entities.iter().copied().collect(),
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
        Ok(Self {
            seed: snapshot.seed,
            tick: snapshot.tick,
            next_entity_id: snapshot.next_entity_id,
            entities,
            lifecycle: Lifecycle::Paused,
        })
    }
}
