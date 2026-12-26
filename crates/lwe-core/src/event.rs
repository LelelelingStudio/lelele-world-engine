use crate::{World, WorldError};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::Value;
use std::{
    cmp::Reverse,
    collections::{BTreeMap, HashSet},
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    pub tick: u64,
    pub priority: i32,
    pub sequence: u64,
    pub event_type: String,
    pub schema_version: u32,
    pub payload: Value,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EventQueueSnapshot {
    pub next_sequence: u64,
    #[serde(default)]
    pub events: Vec<Event>,
}

#[derive(Debug, Clone, Default)]
pub struct EventQueue {
    next_sequence: u64,
    events: Vec<Event>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventQueueError {
    InvalidEventType,
    InvalidSchemaVersion,
    SequenceExhausted,
    InvalidSnapshot,
    Payload(String),
}

impl std::fmt::Display for EventQueueError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidEventType => write!(f, "event type ID must not be empty"),
            Self::InvalidSchemaVersion => {
                write!(f, "event schema version must be greater than zero")
            }
            Self::SequenceExhausted => write!(f, "event sequence space exhausted"),
            Self::InvalidSnapshot => write!(f, "event queue snapshot is invalid"),
            Self::Payload(message) => write!(f, "event payload serialization failed: {message}"),
        }
    }
}

impl std::error::Error for EventQueueError {}

impl EventQueue {
    pub fn schedule<T: Serialize>(
        &mut self,
        tick: u64,
        priority: i32,
        event_type: impl Into<String>,
        schema_version: u32,
        payload: &T,
    ) -> Result<u64, EventQueueError> {
        let event_type = event_type.into();
        if event_type.trim().is_empty() {
            return Err(EventQueueError::InvalidEventType);
        }
        if schema_version == 0 {
            return Err(EventQueueError::InvalidSchemaVersion);
        }
        let payload = serde_json::to_value(payload)
            .map_err(|error| EventQueueError::Payload(error.to_string()))?;
        let sequence = self.next_sequence;
        let next_sequence = sequence
            .checked_add(1)
            .ok_or(EventQueueError::SequenceExhausted)?;
        self.events.push(Event {
            tick,
            priority,
            sequence,
            event_type,
            schema_version,
            payload,
        });
        self.next_sequence = next_sequence;
        Ok(sequence)
    }

    pub fn cancel(&mut self, sequence: u64) -> bool {
        let Some(index) = self
            .events
            .iter()
            .position(|event| event.sequence == sequence)
        else {
            return false;
        };
        self.events.remove(index);
        true
    }

    pub fn len(&self) -> usize {
        self.events.len()
    }

    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    pub fn snapshot(&self) -> EventQueueSnapshot {
        EventQueueSnapshot {
            next_sequence: self.next_sequence,
            events: self.events.clone(),
        }
    }

    pub fn from_snapshot(snapshot: EventQueueSnapshot) -> Result<Self, EventQueueError> {
        let mut sequences = HashSet::with_capacity(snapshot.events.len());
        let mut max_sequence = None;
        for event in &snapshot.events {
            if event.event_type.trim().is_empty()
                || event.schema_version == 0
                || !sequences.insert(event.sequence)
            {
                return Err(EventQueueError::InvalidSnapshot);
            }
            max_sequence =
                Some(max_sequence.map_or(event.sequence, |max: u64| max.max(event.sequence)));
        }
        if max_sequence.is_some_and(|max| snapshot.next_sequence <= max) {
            return Err(EventQueueError::InvalidSnapshot);
        }
        Ok(Self {
            next_sequence: snapshot.next_sequence,
            events: snapshot.events,
        })
    }

    pub(crate) fn pop_next_due(&mut self, current_tick: u64) -> Option<Event> {
        let index = self
            .events
            .iter()
            .enumerate()
            .filter(|(_, event)| event.tick <= current_tick)
            .min_by_key(|(_, event)| (event.tick, Reverse(event.priority), event.sequence))
            .map(|(index, _)| index)?;
        Some(self.events.remove(index))
    }

    pub(crate) fn has_due(&self, current_tick: u64) -> bool {
        self.events.iter().any(|event| event.tick <= current_tick)
    }

    pub(crate) fn requeue(&mut self, event: Event) {
        self.events.push(event);
    }
}

type EventHandler = Box<dyn FnMut(&mut World, &Value) -> Result<(), WorldError>>;

struct EventHandlerRegistration {
    version: u32,
    handler: EventHandler,
}

#[derive(Default)]
pub struct EventRegistry {
    handlers: BTreeMap<String, EventHandlerRegistration>,
}

impl std::fmt::Debug for EventRegistry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let handlers = self
            .handlers
            .iter()
            .map(|(id, handler)| (id, handler.version))
            .collect::<Vec<_>>();
        f.debug_struct("EventRegistry")
            .field("handlers", &handlers)
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventRegistryError {
    InvalidEventType,
    InvalidSchemaVersion,
    DuplicateHandler(String),
}

impl std::fmt::Display for EventRegistryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidEventType => write!(f, "event type ID must not be empty"),
            Self::InvalidSchemaVersion => {
                write!(f, "event schema version must be greater than zero")
            }
            Self::DuplicateHandler(id) => write!(f, "event handler is already registered: {id}"),
        }
    }
}

impl std::error::Error for EventRegistryError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventProcessReport {
    pub tick: u64,
    pub processed_sequences: Vec<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventProcessError {
    InvalidBudget,
    World(WorldError),
    UnknownHandler {
        event_type: String,
        sequence: u64,
        completed_sequences: Vec<u64>,
    },
    VersionMismatch {
        event_type: String,
        sequence: u64,
        expected_version: u32,
        actual_version: u32,
        completed_sequences: Vec<u64>,
    },
    HandlerFailed {
        event_type: String,
        sequence: u64,
        completed_sequences: Vec<u64>,
        source: WorldError,
    },
    BudgetExceeded {
        tick: u64,
        limit: usize,
        processed_sequences: Vec<u64>,
    },
}

impl std::fmt::Display for EventProcessError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidBudget => write!(f, "event processing budget must be greater than zero"),
            Self::World(error) => write!(f, "world cannot process events: {error}"),
            Self::UnknownHandler {
                event_type,
                sequence,
                ..
            } => write!(f, "no handler registered for event {event_type} (sequence {sequence})"),
            Self::VersionMismatch {
                event_type,
                expected_version,
                actual_version,
                ..
            } => write!(
                f,
                "event {event_type} schema version mismatch: queued {actual_version}, registered {expected_version}"
            ),
            Self::HandlerFailed {
                event_type,
                sequence,
                source,
                ..
            } => write!(f, "event handler {event_type} failed at sequence {sequence}: {source}"),
            Self::BudgetExceeded { tick, limit, .. } => {
                write!(f, "event processing budget {limit} exceeded at tick {tick}")
            }
        }
    }
}

impl std::error::Error for EventProcessError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::World(error) => Some(error),
            Self::HandlerFailed { source, .. } => Some(source),
            _ => None,
        }
    }
}

impl EventRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register<T, F>(
        &mut self,
        event_type: impl Into<String>,
        version: u32,
        mut handler: F,
    ) -> Result<(), EventRegistryError>
    where
        T: DeserializeOwned + 'static,
        F: FnMut(&mut World, T) -> Result<(), WorldError> + 'static,
    {
        let event_type = event_type.into();
        if event_type.trim().is_empty() {
            return Err(EventRegistryError::InvalidEventType);
        }
        if version == 0 {
            return Err(EventRegistryError::InvalidSchemaVersion);
        }
        if self.handlers.contains_key(&event_type) {
            return Err(EventRegistryError::DuplicateHandler(event_type));
        }

        let adapter: EventHandler = Box::new(move |world, payload| {
            let decoded = serde_json::from_value::<T>(payload.clone())
                .map_err(|error| WorldError::EventPayload(error.to_string()))?;
            handler(world, decoded)
        });
        self.handlers.insert(
            event_type,
            EventHandlerRegistration {
                version,
                handler: adapter,
            },
        );
        Ok(())
    }

    pub fn process_due(
        &mut self,
        world: &mut World,
        max_events: usize,
    ) -> Result<EventProcessReport, EventProcessError> {
        if max_events == 0 {
            return Err(EventProcessError::InvalidBudget);
        }
        world.ensure_running().map_err(EventProcessError::World)?;
        let mut processed = Vec::new();

        loop {
            if processed.len() == max_events {
                if world.has_due_event() {
                    return Err(EventProcessError::BudgetExceeded {
                        tick: world.tick(),
                        limit: max_events,
                        processed_sequences: processed,
                    });
                }
                break;
            }

            let Some(event) = world.pop_next_due_event() else {
                break;
            };
            let Some(registration) = self.handlers.get_mut(&event.event_type) else {
                let event_type = event.event_type.clone();
                let sequence = event.sequence;
                world.requeue_event(event);
                return Err(EventProcessError::UnknownHandler {
                    event_type,
                    sequence,
                    completed_sequences: processed,
                });
            };
            if registration.version != event.schema_version {
                let event_type = event.event_type.clone();
                let sequence = event.sequence;
                let expected_version = registration.version;
                let actual_version = event.schema_version;
                world.requeue_event(event);
                return Err(EventProcessError::VersionMismatch {
                    event_type,
                    sequence,
                    expected_version,
                    actual_version,
                    completed_sequences: processed,
                });
            }
            if let Err(source) = (registration.handler)(world, &event.payload) {
                return Err(EventProcessError::HandlerFailed {
                    event_type: event.event_type,
                    sequence: event.sequence,
                    completed_sequences: processed,
                    source,
                });
            }
            processed.push(event.sequence);
        }

        Ok(EventProcessReport {
            tick: world.tick(),
            processed_sequences: processed,
        })
    }
}
