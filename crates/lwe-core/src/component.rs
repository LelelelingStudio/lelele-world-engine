use crate::{EntityId, WorldError};
use hecs::{Entity as HecsEntity, World as HecsWorld};
use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;
use std::{
    any::TypeId,
    collections::{BTreeMap, HashMap},
};

/// Stable, application-owned component identity and schema version.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub struct ComponentSchema {
    pub id: String,
    pub version: u32,
}

/// A serialized component value stored in a world snapshot.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ComponentEntry {
    pub entity: EntityId,
    pub schema_id: String,
    pub schema_version: u32,
    pub data: Value,
}

pub(crate) type QueryEntitiesFn = fn(&HecsWorld, &HashMap<HecsEntity, EntityId>) -> Vec<EntityId>;
pub(crate) type ComponentCountFn = fn(&HecsWorld) -> usize;
pub(crate) type HasComponentFn = fn(&HecsWorld, HecsEntity) -> bool;
pub(crate) type SerializeComponentsFn = fn(
    &HecsWorld,
    &HashMap<HecsEntity, EntityId>,
    &str,
    u32,
) -> Result<Vec<ComponentEntry>, WorldError>;
pub(crate) type DeserializeComponentFn =
    fn(&mut HecsWorld, HecsEntity, &Value) -> Result<(), WorldError>;

#[derive(Clone, Copy, Debug)]
pub(crate) struct ComponentRegistration {
    pub(crate) version: u32,
    pub(crate) type_id: TypeId,
    pub(crate) query_entities: QueryEntitiesFn,
    pub(crate) component_count: ComponentCountFn,
    pub(crate) has_component: HasComponentFn,
    pub(crate) serialize_components: SerializeComponentsFn,
    pub(crate) deserialize_component: DeserializeComponentFn,
}

/// Runtime type registry used to keep stable schema IDs separate from Rust type identities.
///
/// The registry must be supplied when restoring a snapshot because serialized data alone cannot
/// reconstruct Rust component types or their deserializers.
#[derive(Clone, Debug, Default)]
pub struct ComponentRegistry {
    by_id: BTreeMap<String, ComponentRegistration>,
    by_type: HashMap<TypeId, String>,
}

impl ComponentRegistry {
    pub fn register<T>(&mut self, id: impl Into<String>, version: u32) -> Result<(), WorldError>
    where
        T: hecs::Component + Serialize + DeserializeOwned + Clone,
    {
        let id = id.into();
        if id.trim().is_empty() {
            return Err(WorldError::InvalidSchemaId);
        }
        if version == 0 {
            return Err(WorldError::InvalidSchemaVersion);
        }

        let type_id = TypeId::of::<T>();
        if let Some(existing) = self.by_id.get(&id) {
            if existing.version != version {
                return Err(WorldError::SchemaVersionConflict(id));
            }
            if existing.type_id != type_id {
                return Err(WorldError::ComponentTypeMismatch(id));
            }
            return Ok(());
        }
        if let Some(existing_id) = self.by_type.get(&type_id) {
            return Err(WorldError::ComponentTypeAlreadyRegistered(
                existing_id.clone(),
            ));
        }

        self.by_id.insert(
            id.clone(),
            ComponentRegistration {
                version,
                type_id,
                query_entities: query_entities::<T>,
                component_count: component_count::<T>,
                has_component: has_component::<T>,
                serialize_components: serialize_components::<T>,
                deserialize_component: deserialize_component::<T>,
            },
        );
        self.by_type.insert(type_id, id);
        Ok(())
    }

    pub(crate) fn registration<T: 'static>(
        &self,
        id: &str,
    ) -> Result<&ComponentRegistration, WorldError> {
        let registration = self
            .by_id
            .get(id)
            .ok_or_else(|| WorldError::UnknownSchema(id.to_owned()))?;
        if registration.type_id != TypeId::of::<T>() {
            return Err(WorldError::ComponentTypeMismatch(id.to_owned()));
        }
        Ok(registration)
    }

    pub(crate) fn contains_schema(&self, id: &str) -> bool {
        self.by_id.contains_key(id)
    }

    pub(crate) fn registration_by_id(
        &self,
        id: &str,
    ) -> Result<&ComponentRegistration, WorldError> {
        self.by_id
            .get(id)
            .ok_or_else(|| WorldError::UnknownSchema(id.to_owned()))
    }

    pub(crate) fn schemas(&self) -> impl Iterator<Item = ComponentSchema> + '_ {
        self.by_id.iter().map(|(id, registration)| ComponentSchema {
            id: id.clone(),
            version: registration.version,
        })
    }

    pub(crate) fn query_entities(
        &self,
        id: &str,
        world: &HecsWorld,
        reverse: &HashMap<HecsEntity, EntityId>,
    ) -> Result<Vec<EntityId>, WorldError> {
        let registration = self.registration_by_id(id)?;
        Ok((registration.query_entities)(world, reverse))
    }

    pub(crate) fn component_count(&self, world: &HecsWorld) -> usize {
        self.by_id
            .values()
            .map(|registration| (registration.component_count)(world))
            .sum()
    }

    pub(crate) fn serialize_all(
        &self,
        world: &HecsWorld,
        reverse: &HashMap<HecsEntity, EntityId>,
    ) -> Result<Vec<ComponentEntry>, WorldError> {
        let mut entries = Vec::new();
        for (id, registration) in &self.by_id {
            entries.extend((registration.serialize_components)(
                world,
                reverse,
                id,
                registration.version,
            )?);
        }
        entries.sort_by_key(|entry| (entry.entity, entry.schema_id.clone()));
        Ok(entries)
    }

    pub(crate) fn deserialize_one(
        &self,
        id: &str,
        world: &mut HecsWorld,
        entity: HecsEntity,
        data: &Value,
    ) -> Result<(), WorldError> {
        let registration = self.registration_by_id(id)?;
        if (registration.has_component)(world, entity) {
            return Err(WorldError::InvalidSnapshot);
        }
        (registration.deserialize_component)(world, entity, data)
    }
}

fn query_entities<T: hecs::Component>(
    world: &HecsWorld,
    reverse: &HashMap<HecsEntity, EntityId>,
) -> Vec<EntityId> {
    let mut entities = world
        .query::<(HecsEntity, &T)>()
        .iter()
        .filter_map(|(entity, _)| reverse.get(&entity).copied())
        .collect::<Vec<_>>();
    entities.sort_unstable();
    entities
}

fn component_count<T: hecs::Component>(world: &HecsWorld) -> usize {
    world.query::<&T>().iter().count()
}

fn has_component<T: hecs::Component>(world: &HecsWorld, entity: HecsEntity) -> bool {
    world.satisfies::<&T>(entity)
}

fn serialize_components<T: hecs::Component + Serialize>(
    world: &HecsWorld,
    reverse: &HashMap<HecsEntity, EntityId>,
    schema_id: &str,
    schema_version: u32,
) -> Result<Vec<ComponentEntry>, WorldError> {
    world
        .query::<(HecsEntity, &T)>()
        .iter()
        .map(|(entity, value)| {
            let external_id = reverse
                .get(&entity)
                .copied()
                .ok_or(WorldError::InvalidSnapshot)?;
            let data = serde_json::to_value(value)
                .map_err(|error| WorldError::ComponentData(error.to_string()))?;
            Ok(ComponentEntry {
                entity: external_id,
                schema_id: schema_id.to_owned(),
                schema_version,
                data,
            })
        })
        .collect()
}

fn deserialize_component<T: hecs::Component + DeserializeOwned>(
    world: &mut HecsWorld,
    entity: HecsEntity,
    data: &Value,
) -> Result<(), WorldError> {
    let component = serde_json::from_value::<T>(data.clone())
        .map_err(|error| WorldError::ComponentData(error.to_string()))?;
    world
        .insert_one(entity, component)
        .map_err(|_| WorldError::InvalidSnapshot)
}
